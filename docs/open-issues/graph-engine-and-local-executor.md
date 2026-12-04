---
kind: todo
---
# No task graph engine and no local executor exist yet

## Summary

Build the core's graph of tasks, run in the foreground, and the first executor backend: a local executor, run in a process of its own, that starts tasks, returns a handle per task and kills them.

## Details

### What

ventus runs a campaign as a graph of tasks: a task may need others to finish first, a study groups its tasks, and a study's preparation is a task that adds that study's tasks to the graph, once. The engine tracks each task's state and the set of tasks ready to run. This item builds that engine, running a campaign in the foreground, with:

- a local executor, the first executor backend, run in a process of its own and speaking the protocol of `register@protocol@design`: it declares its capacities, starts a task, returns an opaque handle for it, reports its end, and kills it;
- a first placement rule, such as starting the first ready task that fits in the free cores, preparations first, which `issue@ventus@scheduling-policy` replaces;
- the default of `unschedulable-modes`, refusing a campaign whose task asks for more than the executor provides; its two other outcomes, skipping the study and running the task anyway, come in `issue@ventus@scheduling-policy`;
- a stop from the terminal that kills every task through the executor.

It also builds the manifest's reader, the options' values, the built-ins and the record's inputs that these heads leave to it: `design@ventus@project-manifest`, `design@ventus@manifest-search`, `design@ventus@backend-option-values`, `design@ventus@builtins-in-the-ventus-binary`, `design@ventus@capability-refused-at-creation`, `design@ventus@environment-not-recorded`, `design@protocol@task-stdio-not-inherited`, `design@protocol@study-selection`, whose filtering by identities and labels it builds, and `design@ventus@campaign-record`, whose recording of the selection as given and of the studies it resolved to it builds. The syntax in which the user gives that selection, the patterns over identities and labels, is not decided: it is this item's open question.

The main open questions are the split spec's threads `generic-dag-core` (approved: the core runs a graph of opaque tasks, a preparation may add tasks once) and `prepare-first` (new), what the local executor's handle holds (`durable-handles`: the spec proposes the process group and enough to reject a reused process id), who supervises the tasks when the core dies, and how the local executor runs on a host other than Linux. On that last point, the owner's statement on Windows is in `issue@ventus@goal-reuse-across-projects`. The earlier tool reads `/proc` for its process control (`#zombie-dead`, `#pid-files`), which does not carry over to Windows.

The engine and the executor this item builds are a first shape; later items change them as they need, and may redesign them (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: its study queue and the isolation of its studies (`#study-queue`, `#study-isolation`, section 6 of its design document), its phases (section 5), its process groups in `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py` (`run_in_group`), `#zombie-dead`, `#group-not-ours`, and its two-staged stop (section 6 of its design document); and section 3.1 of the split spec, where the task replaces the study as the unit of work.

It depends on `register@protocol@design` and `issue@ventus@testing-architecture`. Its tests stand for a project with the shared mock backend and fixtures of `issue@ventus@testing-architecture`, which this item extends with what its own tests need.

### Why it matters

Every later item runs on this engine. It serves `goal@campaign-ends-early`, since only a graph of tasks lets the work be ordered and placed, `goal@complete-stop`, since the handle is how a stop reaches each task, `goal@easy-adaptation`, since the local executor is the first executor backend, and `goal@reuse-across-projects`. It bears on `design@ventus@maintenance-crate`, whose premise that the core is written in Rust stays the owner's report until the core is built, and on `design@ventus@no-code-from-vnv-pipeline`, whose argument rests on a core built around a graph of tasks.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

### Leads from the design of the backend protocol

- CTest runs a fixture's setup once before the tests that require it, skips those tests when the
  setup fails, always runs the cleanup, and pulls the setup and the cleanup into a partial run.
  Source: `path@ventus@docs/grounding/ctest.md`. It is the closest prior art the survey found for
  tasks that other tasks need to finish first: the item decides whether a failed task skips its
  dependents, and whether a task can be declared to run whatever its dependencies' outcome, as a
  cleanup would.
- LSP, DAP and BSP added progress tied to the request that caused it after their first versions:
  LSP's work-done progress in 3.15, DAP's progress events behind the capability
  `supportsProgressReporting`, BSP's `originId`. Source: `path@ventus@docs/grounding/lsp.md`,
  `path@ventus@docs/grounding/dap.md`, `path@ventus@docs/grounding/bsp.md`. Under
  `design@protocol@only-ventus-initiates` a backend sends no notification, so
  progress of a long project request, such as `project/studies` over hundreds of studies, has no
  channel; the item decides whether one is needed, and the survey reads it as a capability for
  later.
- A scheduler may start a task twice: DRMAA2 has the states `REQUEUED` and `REQUEUED_HELD`. Source:
  `path@ventus@docs/grounding/drmaa2.md`, and argument 44 of the design of the backend protocol,
  which recorded the finding. The engine meets a task whose working directory already holds the
  files of a first start; the item decides whether a task's outputs must tolerate a second start.
- MCP asks that every request have a timeout, and that the sender cancel the request when it
  expires; it may reset the timeout on progress, keeping a maximum. Source:
  `path@ventus@docs/grounding/mcp.md`. Under `design@protocol@one-request-at-a-time` a request is
  cancelled by ending the backend process, and `design@protocol@start-timeout` bounds only the
  start of a backend; this item, which builds the behaviour of `project/studies`,
  `project/prepare` and `project/tasks`, decides how long ventus waits for each answer.
- PSI/J and Nextflow write a task's exit code to a file beside the job, since the scheduler forgets
  finished jobs and a process id gives no exit code after a reattach; Nextflow waits up to
  `exitReadTimeout` for that file after the job ended. PSI/J's local executor, which keeps only a
  process id, reports exit code 0 for every reattached job. Source:
  `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/nextflow.md`.
  `design@protocol@handle-read-by-any-process` requires that any process of the executor backend
  read a task's exit status from its handle; what the local executor's handle holds, and how long
  it waits for an exit file, are this item's.
- Premortem cause 2 of the design of the backend protocol: statelessness is too costly for a large
  project, a project backend reading hundreds of studies again on every request. Source: the
  section "Premortem" of the design of the backend protocol, cause 2, on
  `design@protocol@stateless-backends`. A measurement of a real backend's cost of statelessness is
  this item's.
- Premortem cause 7 of the design of the backend protocol: waiting dominates campaigns of many
  short tasks. With a polling interval of about one second and tasks of minutes the delay is small;
  with many tasks of a few seconds it is not. Source: the section "Premortem" of the design of the
  backend protocol, cause 7, on `design@protocol@executor-declaration`,
  `design@protocol@executor-wait` and `design@protocol@only-ventus-initiates`. A measurement of the
  delay between a task's end and its dependent's start is this item's.
- Premortem cause 6 of the design of the backend protocol: the stop does not work on Windows.
  Source: the section "Premortem" of the design of the backend protocol, cause 6, on
  `design@protocol@stop-sequence`; no test runs the stop on Windows, a check that
  `issue@ventus@testing-architecture` holds as a lead.
  The stop sequence on Windows skips the request to terminate and goes from closing stdin to
  `TerminateProcess`; how the local executor kills a task's process tree on Windows is also this
  item's, as the harvest of the design of the backend protocol left it. This adds to the
  entry's question of a host other than Linux: the earlier tool killed a study's process group once
  its leading process was reaped, "a shell, kernel or solver child of a finished study is never
  wanted" (`path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 774 on `next`).
- Premortem cause 3 of the design of the backend protocol: built-ins drift from the protocol
  through shortcuts into ventus's internals. Source: the section "Premortem" of the design of the
  backend protocol, cause 3, on `design@ventus@builtin-through-protocol`. It is a claim of the step
  of this item that builds the first built-in: its crate depends on the protocol crate only, as
  `cargo tree` shows.
- Premortem cause 8 of the design of the backend protocol: a stray `ventus.toml` in a parent
  directory is picked up. Source: the section "Premortem" of the design of the backend protocol,
  cause 8, on `design@ventus@manifest-search`. It is a claim of the step of this item that builds
  the manifest's reader: ventus prints the manifest's path before it starts anything.
- The manifest's search up to the filesystem root, its argv command lines and its relative paths
  must hold on Windows too: drive roots, path separators, launching a script. Source: the second
  record search of the design of the backend protocol, its verdict on
  `issue@ventus@goal-reuse-across-projects`; `design@ventus@project-manifest` and
  `design@ventus@manifest-search`.
  This item builds the reader.
- The manifest's reader names a backend for each role it starts, since each backend process holds
  exactly one role (`design@protocol@one-role-per-backend-process`), and one program may serve
  either role, chosen by its argv (`design@protocol@program-may-serve-either-role`); how the
  manifest's `[backends]` says which argv serves which role is this item's to decide. Source: the
  section "Later consequences" of the design of the backend protocol, on its thread on the roles a
  program serves.
- The supervision accepts whatever role a reply to `initialize` declares: `BackendCommand` carries
  no expected role, so a process started to serve the role `executor` that replies `project` is
  accepted. Whether ventus refuses a process whose role differs from the one it was started for is
  this item's to decide, with the manifest's reader. Source: the code-claims review before the
  merge of slice 3 of the milestone of the backend protocol; `path@protocol@src/supervision.rs`, the
  function `handshake`.
- The earlier tool failed only the study whose backend made a defect in a declaration: "One study's
  failure is never the campaign's" (`#study-isolation`). Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 723 on `next`, and line 1119 on `next`
  for a declaration the backend's `artifacts` makes. `design@protocol@error-codes` gives the error
  codes a backend answers, not what ventus does with an error answer to a per-study request such as
  `project/tasks` or `project/artifacts`; this item decides it.
- `design@protocol@not-produced-declared` has `project/artifacts` answered also after a study's
  task failed. The earlier tool's argument: extractors run on every study whose process
  ended, failed ones included, since "the task list of a failed study is what explains the failure"
  (`path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 1123 to 1125 on `next`), and a failed
  study has its viewer (`#failed-viewed`, line 1041 on `next`). This item schedules the request
  after a failed task, which no dependent task follows.
- The earlier tool freed a study's `build/` only after the study and its archive step both
  succeeded, kept it on failure for diagnosis, and recorded a failed cleanup as a problem of the
  study (`#build-cleanup`). Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 264 on
  `next`; `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`, line 239;
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/trust/backend.py`, lines 318 to 328.
  A full TrioCFD campaign writes up to a few TB of `build/`, a figure the developers gave, not
  measured. No message runs after the checks, and a project's task cannot depend on ventus's
  comparison tasks; the item decides whether the graph offers a step after the checks, which no goal
  requires and `goal@durable-record` permits, since undeclared outputs stay outside the record.
- The earlier tool paused its queue while the machine's scheduler did not answer, retrying every 60
  s, since otherwise every remaining study "would be marked failed within minutes"
  (`#sserver-watch`). Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 555 on
  `next`. The task states of `design@protocol@task-states` have no answer meaning that the
  scheduler behind an executor accepts no work; the item decides what the engine does when `executor/start` fails for that reason. An argued reading, not a ruling:
  `goal@unattended-campaigns` fails if a scheduler outage marks every remaining task failed.
- Where the crates this item creates live, the core's binary among them, follows
  `design@ventus@crates-directory`: under `crates/` if the project publishes or means to publish
  the crate, outside it otherwise. Source: the record search of the in-change decision on the layout of the crates, met
  at the slice of the milestone of the backend protocol that built the framing and the handshake.
- The earlier tool tells a refusal from a defect: "A :class:`VnvError` is a refusal: the command
  could not do what it was asked, and its message says why", and any other exception "is a defect
  or a crash" (`path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/model/errors.py`, lines 3 to 6
  on `next`); and its runner treats a backend's failure by the step that raised it, the study failed
  or a problem of the study. The protocol's error answers tell -32602, params the handler refused,
  from -32603, the handler failed (`design@protocol@error-codes`), and name no such outcome; this
  item decides what ventus does with each error answer, per method. Source: the comparison with the
  earlier tool at the design audit of the slice of the milestone of the backend protocol that
  built the framing and the handshake.
- The earlier tool refuses, before a campaign starts, a project whose scheduler is not reachable,
  "start it first: vnv never starts it"
  (`path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/campaign.py`, lines 128 to 133 on
  `next`), and a project whose executable choice fails (`select_executable` raising
  `ExecutableError`). They are checks at the creation of a campaign, beside the refusal of a
  capability a backend lacks, `design@ventus@capability-refused-at-creation`, which this item
  builds. Source: the same comparison.
- A process that a backend starts and that inherits the backend's standard error keeps that pipe
  open after the backend ends: the stop of the backend then waits for it at most one second, and
  the process's later lines go on into the backend's log, mixed with those of the backend's next
  process; one that inherits its standard output delays the detection of the backend's crash by the
  same second; one that inherits its standard input keeps blocked, until it ends, the write of a
  request larger than the pipe's buffer, which the supervision makes on a thread of its own so that
  the crash is still seen. `design@protocol@task-stdio-not-inherited` keeps a task off all three:
  its standard input is none of the backend's, and its standard output and standard error go to the
  files its description names, both required members of `TaskDescription` in
  `path@protocol@src/task.rs`. How the local executor gives each task these is this item's, as
  that head says. Source: the review of the supervision of a
  backend, the slice of the milestone of the backend protocol that built it; the constant
  `DRAIN_AFTER_EXIT` in `path@protocol@src/supervision.rs`.
- `design@protocol@backend-options` gives this item the check of each option value against its
  declaration, and `design@protocol@option-values-in-initialize` leaves to it which values the first
  `initialize` of a campaign carries: ventus reads a backend's declarations only in the reply to
  that request, so it cannot send defaults it has not read, nor check values against a declaration
  before the backend has answered once. `design@ventus@backend-option-values` has ventus check each
  value before the campaign starts and send the values in `initialize`, an option set nowhere
  taking its default; this item decides how, for instance a first `initialize` with no values whose
  reply gives the declarations, then a restart with the checked values. Source: the review before
  the merge of slice 4 of the milestone of the backend protocol.
- An option value is `OptionValue` of `path@protocol@src/options.rs`, an untagged enum read in the
  order boolean, integer, number, string: a whole number written `4.0` decodes as
  `OptionValue::Number(4.0)`, not as an integer, while JSON Schema's type `integer` admits it; and
  a non-finite number, NaN or an infinity, is written as `null`, which decodes as no variant. The
  check of a value against an option of type `integer`, which this item builds, meets the first;
  a value ventus records and sends again meets the second. Measured by decoding `4.0` and writing
  `OptionValue::Number(f64::NAN)` and `OptionValue::Number(f64::INFINITY)` with serde_json, through
  a program that links the protocol crate. Source: the review before the merge of slice 4.
- A refusal of `initialize`, -32001 or -32003, or a reply to it that `decode_result` refuses,
  counts toward the restart bound, and the next request
  starts the backend again, though the refusal repeats at every start: whether it fails the backend
  at once is `issue@protocol@initialize-refusal-restarts`, which this item, the first caller of the
  supervision, decides. Source: the review before the merge of slice 4 of the milestone of the
  backend protocol.
- The results of `project/studies`, `project/tasks`, `executor/status` and `executor/wait`, which
  this item reads, are read with `decode_result` (`design@protocol@result-members-refused`), whose
  time grows with the square of the members a list repeats with their absent value, 27.4 s for
  16000 studies each holding `"skip_reason": null`: `issue@protocol@decode-result-quadratic`. Source:
  the re-review before the merge of slice 4 of the milestone of the backend protocol.
- Nothing in `ventus-protocol` checks that the reply to `initialize` holds `executor` exactly when
  its role is `executor`, as `design@protocol@executor-declaration` asks; the doc comment of
  `InitializeResult` in `path@protocol@src/initialize.rs` says so. Checking the values a reply
  holds, as checking option values, is this item's. Source: the code-claims review before the merge
  of slice 4 of the milestone of the backend protocol.

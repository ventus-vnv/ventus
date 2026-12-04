---
kind: todo
---
# No run record, artifact declarations or provenance exist yet

## Summary

Design the on-disk record of a campaign, per task, with its logs, its problems and the artifacts a project declares, the version of the project that produced them, and the selection of studies it ran.

## Details

### What

A campaign needs a record that holds, for each task, what ran, where, with which handle, when it started and ended, with which resources, and how it ended; the artifacts each study declares, each with its kind; ventus's own logs and those the project declares; the problems met; the host; and the version of the project that produced the artifacts. Paths inside the record are relative to it. This item designs that record and the messages that feed it: a project backend collects and declares its artifacts and reports the project's version. The record keeps what the campaign ran with, as resolved, and nothing of the environment ventus gives a backend (`design@ventus@campaign-record`, `design@ventus@environment-not-recorded`). How a user selects the studies of a campaign, and that the selection is recorded, are decided by `design@protocol@study-selection` and `design@ventus@campaign-record`: ventus filters the studies `project/studies` returns by the user's patterns on their identities and labels, and the record states both the selection as given and the resolved list. This item designs where the record keeps them.

The main open questions:

- whether records are kept per task, grouped by study, so that the report can show what waits for what (premortem item 7 of the split spec);
- what "the version of the project" is, as a project backend reports it, so that a verdict can name it and a resume can tell whether the project changed;
- what a task's record keeps of its timings and resources, which `issue@ventus@scheduling-policy` reads for its estimates and its replay (the thread `replay-sim`);
- where the record keeps the selection as given and the resolved list of studies.

How a project that describes its studies, rather than writing a backend, is served is `issue@ventus@generic-study-backend`, not this item.

The project backend this item's tests use is the shared mock backend of `issue@ventus@testing-architecture`, which this item extends with what its own tests need; this item writes no backend of a consumer project (`instructions@consumer-projects`). The record's format is a first shape; nothing ventus ships reads the records of the earlier tool (`design@ventus@no-reader-for-earlier-tool-records`), and a later item may change the format without converting older records (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: `#run-directory` and its criterion `run-relocatable`, `#generation-failure`, `#attachment-failure`, `#finalize-result`, `#study-problems`, `#host-record`, `#clean-logs`, `#one-log`, `#source-snapshot`, `#outside-reach`, `#skip-unbuilt`; its record model in `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/model/`, where `RunStore`, in `store.py`, is the class the runner writes the run's records through and the renderer builds its view from, though the runner also writes some files directly, in `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/campaign.py` and `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/extract.py`, and its server, `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/server/`, serves the run's files as static files without `RunStore`; its provenance in `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/provenance.py`; and its selection, `#selection`, `#smoke-selection` and `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/selection.py`.

It depends on `register@protocol@design`, `issue@ventus@testing-architecture` and `issue@ventus@graph-engine-and-local-executor`.

### Why it matters

The checks, the report, the resume and the history all read this record. It serves `goal@durable-record`, which asks for a record complete when moved or archived, `goal@traceable-verdicts`, which needs the version of the project behind each side of a check, `goal@resumable-campaigns`, which needs that version to refuse or rerun work after the project changed. Selection serves the definition of a campaign in `register@goal`, one run of a selection of a project's studies; the earlier tool stated it as its criterion `subset-runs`, any subset of the studies run as a campaign. It bears on `design@ventus@no-compatibility-before-release`, under which the record keeps no compatibility with earlier shapes.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

### Leads from the design of the backend protocol

- The earlier tool kept artifacts and attachments apart in its record: `attachments` as a map from a
  name to a run path, `artifacts` as records of key, kind, role, comparator and its version, every
  option with its value, run path and sha256, or the error that kept the study from producing it. An
  attachment declared with an error was recorded as a problem of the study, never in its
  attachments, since "a study whose archive is missing would read as one that has none to make"
  (`#attachment-failure`). Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 351 to
  367 and line 209 on `next`;
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/model/artifacts.py`, lines 124 to 141.
  `design@protocol@study-attachments` lists attachments in `project/artifacts`,
  each a run-relative path or an error; this item decides where the record keeps them and where it
  keeps an attachment's error.
- An artifact the study was meant to produce and did not was declared with its error, so that the
  comparison says `not_generated` with the reason instead of reading the artifact as removed
  (`#generation-failure`). Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 362 to
  365 on `next`; `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/trust/backend.py`,
  lines 160 to 169. `design@protocol@not-produced-declared` lets each declared
  artifact carry "not produced" with its reason; the record keeps that reason in place of a path and
  a sha256.
- The earlier tool recorded "problems": what a study did not do in full that does not make its
  result wrong, each with its type (`attachment`, `extractor`, `finalize`, `cleanup`, `provenance`),
  a name and a message; a study with problems kept its verdict (`#study-problems`). Its argument:
  failing the study instead would hide a changed report behind a missing archive. Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 738 on `next`;
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/trust/backend.py`, lines 205 to 210.
  The entry names "the problems met" with no message that reports one: a task's end is `ended` with
  an exit code, and nothing says whether a failed task of a study fails the study or is a problem of
  it. The need is not established by a goal; the item decides it, with the checks and report items.
- The earlier tool let the backend judge a study's success and explain a failure: `outcome` returned
  `RunOutcome(exit_status, ok, message)`, TrioCFD's backend requiring exit 0 and
  `build/rapport.pdf`, since `Run_fiche` exits 0 when `pdflatex` is missing, and the message was
  kept as `StudyRecord.message`. Source:
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`, lines 82 to 85 and 212;
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/trust/backend.py`, lines 146 to 158;
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/model/records.py`, line 569;
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 248 to 249 on `next`. The protocol's
  design home, `register@protocol@design`, states no rule for a task's success beyond its exit code, and no channel for a failure message
  from the project: warnings travel only beside an artifact. Whether a record keeps a project's
  failure message is this item's and the report item's; the "exit 0 but no report" case is caught by
  the declared artifact missing.
- The earlier tool recorded at each study's start the executable's sha256 and the commits, and
  recorded one that differed from the campaign's manifest, a rebuild or a checkout during the
  campaign, as a `provenance` problem of the study. Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 170 to 173 on `next`
  (`#executable-choice`). `design@protocol@project-messages` makes `project/provenance` per study,
  and `design@ventus@resume-from-the-record` has a resume compare it; a comparison
  between studies of one campaign is not stated, and the record holds what it would compare.
- The earlier tool recorded the scheduler's budget found at creation, `scheduler_budget` in its
  manifest (`#sserver-ownership`). Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines
  545 to 547 on `next`; `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`, lines
  88 to 94. `design@ventus@campaign-record` lists the resolved manifest and options, the
  selection, and each backend's name and version, not the capacities an executor declares in
  `initialize`; `issue@ventus@scheduling-policy` would read them to replay a campaign.
- DRMAA2's `JobInfo` reports a job's exit status, terminating signal, allocated machines, wall-clock
  time, CPU time, and its submission, dispatch and finish times; PSI/J's `JobStatus` holds a state,
  a time, a message, metadata and an exit code. Source: `path@ventus@docs/grounding/drmaa2.md`,
  `path@ventus@docs/grounding/psij.md`. They bear on the entry's question of what a task's record
  keeps of its timings and resources: the time a task waited in a queue is apart from the time it
  ran.
- go-plugin reads a plugin's stderr line by line and parses lines that hold one JSON object, in its
  hclog format, into levelled log entries. Source: `path@ventus@docs/grounding/go-plugin.md`.
  `design@protocol@logs-on-stderr` sends each backend's logs to its standard error, which the
  supervision copies into a log file, and names no format of their lines; the design of the backend
  protocol had a line be free text or one JSON object, with no field named, and the survey proposed
  a level and a message. This item decides whether the record keeps a level, which lets the
  report sort a backend's log.
- The error answers of a backend carry free text: the data of -32602 and -32603 that answer a
  request the backend's handler refused or failed is the handler's string saying why
  (`design@protocol@error-data-says-why`), for ventus to record. The earlier tool rewrote a path of the run
  in the free text it recorded as `<run>/...` ("Free text names a path of the run as `<run>/...`.",
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 381 on `next`), and its open issue
  `error-consistency` found error text written in three formats and asks for "one function that
  formats an exception for a record or a message"
  (`path@elsewhere@tools/vnv-pipeline/open-issues/error-consistency.md`, lines 5 to 9 and 53 to 58
  on `next`). This item decides whether the record keeps a backend's error text as given, and in
  which form. Source: the comparison with the earlier tool at the design audit of slice 1, the
  framing and the handshake, of the milestone of the backend protocol.
- The result of `project/artifacts`, which this item reads, is read with `decode_result`
  (`design@protocol@result-members-refused`), whose time grows with the square of the members a
  list repeats with their absent value: `issue@protocol@decode-result-quadratic`. Source: the
  re-review before the merge of slice 4 of the milestone of the backend protocol.

### Leads from the discussion of the shared service

The second design discussion of the milestone of the backend protocol, which removed the
comparator role from the protocol and set `goal@shared-service`.

- A campaign reports to a service while it runs and once it has ended (`goal@shared-service`), so
  its record can be uploaded in parts while the campaign runs; a copy the service received only in
  part is shown as incomplete (`goal@durable-record`), and the owner suggested a retry of the upload
  from a finished campaign, a lead of `issue@ventus@history-and-approval-server`. The record's
  layout, which this item designs, decides what a part is. Source: the session's lead for the record
  item, discussion 2, round 2, of the milestone of the backend protocol.
- An artifact of the `verdict` kind carries the name, the version and the options of a project's
  own check and an optional details file, which the record keeps
  (`design@ventus@project-verdict-kind`).

---
kind: todo
---
# No run record, result declarations or provenance exist yet

## Summary

Design the on-disk record of a campaign, per task, with its logs, its problems and the results a project declares, the version of the project that produced them, and the selection of studies it ran.

## Details

### What

A campaign needs a record that holds, for each task, what ran, where, with which handle, when it started and ended, with which resources, and how it ended; the results each study declares, each with its kind; ventus's own logs and those the project declares; the problems met; the host; and the version of the project that produced the results. Paths inside the record are relative to it. This item designs that record and the messages that feed it: a project adaptation collects and declares its results and reports the project's version. How a user selects the studies of a campaign, and that the selection is recorded, are decided by `milestone@plans@adaptation-protocol` (#study-selection): ventus filters the studies `project/studies` returns by the user's patterns on their identities and labels, and the record states both the selection as given and the resolved list. This item designs where the record keeps them.

The main open questions:

- whether records are kept per task, grouped by study, so that the report can show what waits for what (premortem item 7 of the split spec);
- what "the version of the project" is, as a project adaptation reports it, so that a verdict can name it and a resume can tell whether the project changed;
- what a task's record keeps of its timings and resources, which `issue@ventus@scheduling-policy` reads for its estimates and its replay (the thread `replay-sim`);
- where the record keeps the selection as given and the resolved list of studies.

How a project that describes its studies, rather than writing an adaptation, is served is `issue@ventus@generic-study-adaptation`, not this item.

The project adaptation this item's tests use is the shared mock adaptation of `issue@ventus@testing-architecture`, which this item extends with what its own tests need; this item writes no adaptation of a consumer project (`instructions@consumer-projects`). The record's format is a first shape; nothing ventus ships reads the records of the earlier tool (`design@ventus@no-reader-for-earlier-tool-records`), and a later item may change the format without converting older records (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: `#run-directory` and its criterion `run-relocatable`, `#generation-failure`, `#attachment-failure`, `#finalize-result`, `#study-problems`, `#host-record`, `#clean-logs`, `#one-log`, `#source-snapshot`, `#outside-reach`, `#skip-unbuilt`; its record model in `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/model/`, where `RunStore`, in `store.py`, is the class the runner writes the run's records through and the renderer builds its view from, though the runner also writes some files directly, in `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/campaign.py` and `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/extract.py`, and its server, `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/server/`, serves the run's files as static files without `RunStore`; its provenance in `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/provenance.py`; and its selection, `#selection`, `#smoke-selection` and `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/selection.py`.

It depends on `milestone@plans@adaptation-protocol`, `issue@ventus@testing-architecture` and `issue@ventus@graph-engine-and-local-executor`.

### Why it matters

The checks, the report, the resume and the history all read this record. It serves `goal@durable-record`, which asks for a record complete when moved or archived, `goal@traceable-verdicts`, which needs the version of the project behind each side of a check, `goal@resumable-campaigns`, which needs that version to refuse or rerun work after the project changed. Selection serves the definition of a campaign in `register@goal`, one run of a selection of a project's studies; the earlier tool stated it as its criterion `subset-runs`, any subset of the studies run as a campaign. It bears on `design@ventus@no-compatibility-before-release`, under which the record keeps no compatibility with earlier shapes.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

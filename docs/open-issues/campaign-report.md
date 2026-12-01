---
kind: todo
---
# No campaign report exists yet

## Summary

Design the report of a campaign: a static page built from its record that opens as a file in a web browser, updated while the campaign runs, showing each study's tasks, checks and verdict. Its end is the first state of ventus usable end to end.

## Details

### What

A campaign's report is read from its record. It opens in a web browser with no server running and without the project's environment, shows each study with its tasks, its artifacts, their checks and its verdict, shows artifacts missing on either side, and is updated while the campaign runs. This item designs and builds it. At its end, ventus runs a campaign end to end in the foreground: a project backend, a local executor, a record, checks against a reference, and a report. That is the first state of ventus a user can use.

The main open questions:

- what the report shows of the graph of tasks, so that a reader sees what waits for what (premortem item 7 of the split spec);
- how a comparator supplies its display, under the contract of `issue@ventus@checks-and-references`, where comparators for kinds of artifacts are adapted in any language as the third role of the protocol, and its display is written into the record as static files when the check runs, as `milestone@plans@backend-protocol` decides (#comparator-role, #display-at-check);
- how the report updates during a campaign without a server that the running campaign owns (the earlier tool's `#two-servers`);
- what it shows of how each verdict was reached.

The report is a first shape; later items, such as `issue@ventus@history-and-approval-server`, may change it (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: its renderer, `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/render/`; `#rendered-report`, `#report-shape`, `#filter`, `#stable-controls`, `#refused-document`, `#failed-viewed`, `#diff-viewer`, `#two-servers`; and its criterion `opens-without-env`, as the split spec names it.

It depends on `issue@ventus@run-record-and-provenance` and `issue@ventus@checks-and-references`.

### Why it matters

Until a report exists, no user can read what a campaign found. It serves `goal@durable-record`, which asks that the report open with no server and without the project's environment, `goal@early-results`, which asks that a user learn early how much is failing, `goal@traceable-verdicts`, since the report is where a verdict says how it was reached, and `goal@strict-verdicts`, which asks that a missing result be shown, never passed over.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

---
kind: todo
---
# No history of campaigns and no approval of results exist yet

## Summary

Design how a project keeps the campaigns it chooses, compares any two, shows each study's history over time, and collects people's approval of results.

## Details

### What

Beyond one campaign, the people of a project keep some campaigns, compare two of them, follow each study's results over time, and approve results, a study as a whole or one result at a time. This item designs and builds that. The owner sketched an architecture for it, a permanent server that campaigns report to, with prior art the owner named; the sketch and its hedges are in `issue@ventus@goal-campaign-history`, and are not decided design.

The main open questions are the ones the sketch leaves: whether a server is the shape, and which existing system it reuses; identity management; how a campaign reports to it while keeping its full record locally; where approval states live and how a campaign's record may carry a copy of them; how a campaign joins the timeline of a project's history or stays a side campaign; and the prior art that a survey of this project would read.

It builds on the record, the checks and the report as they stand, and may change them (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: `#save-step` and its module `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/save.py`; `#two-servers`; and its open issues `archive-server`, `run-comparison-gate` and `dry-run`.

It depends on `issue@ventus@run-record-and-provenance`, `issue@ventus@checks-and-references` and `issue@ventus@campaign-report`.

### Why it matters

It serves `goal@campaign-history`, the campaigns a project keeps, compared and shown over time, and `goal@human-approval`, the approval of results kept and shown in that history. It also bears on `goal@durable-record`: a campaign that reports to a server still keeps a record complete without it.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

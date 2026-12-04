---
kind: todo
---
# The record of vnv-pipeline is not yet sorted into ventus's record

## Summary

vnv-pipeline's design, binding criteria, open issues and split spec hold decisions and evidence ventus can reuse; each needs a destination in ventus's record.

## Details

### What

ventus carries over no code of the earlier Python tool (`design@ventus@no-code-from-vnv-pipeline`); its record is source material. The TrioCFD repository holds the earlier Python tool, vnv-pipeline, under `path@elsewhere@tools/vnv-pipeline/`, and the spec of its split into a standalone project, `path@elsewhere@tools/vnv-pipeline/docs/specs/task-graph-core.md`, on the branch `next` of TrioCFD's repository, which holds the current state of both (`instructions@earlier-tool`); both are source material, not ventus's record. Where the split spec and the earlier tool's design document differ, the design document holds, by the spec's own statement in its opening section. The parts to sort, each with the destination the knowledge table of `primer@where-knowledge-goes` proposes:

- the design document, `path@elsewhere@tools/vnv-pipeline/docs/design.md`, which names 71 distinct slugs of the form `#<slug>`, its decisions among them (counted with `grep -oE` over backticked `#` spans, leaving out two colour codes): a design head where ventus keeps the decision and it is built, a rejected design where its argument rejected a rival on evidence, nothing where it is specific to TrioCFD or to the Python implementation;
- its binding criteria, section 12: most are now covered by the goals of ventus, or are design;
- its conditions of use, section 13: a design head of absence each, where ventus keeps the condition;
- its open issues, `path@elsewhere@tools/vnv-pipeline/open-issues/`: an issue of ventus where the gap survives the rewrite;
- the split spec: its threads and its premortem feed the design discussions of the core.

Which decisions still hold for a Rust core with separate backends is not established.

### Why it matters

Decisions of vnv-pipeline that are not carried over are argued again from nothing, or lost, with the evidence some of them rest on, such as the check that a detached campaign survives a logout.

### What would close it

Each part above has a destination ruled, carried out as each piece of ventus is designed and built, and this entry lists none left.

### Leads from the design of the backend protocol

- A comparison of the earlier tool's concepts at the boundary between its core and its backends,
  against the design of `milestone@plans@backend-protocol`, found concepts with no place in the
  design, each now a lead in the entry of the item it bears on: `#attachment-failure`,
  `#archive-attached`, `#generation-failure`, `#failed-viewed`, `#missing-side` and `#view-dir`,
  answered by #study-attachments, #artifacts-after-failure and #one-sided-check, the last a property
  of ventus's built-in comparisons, with `issue@ventus@checks-and-references`, since that
  milestone's second discussion; and, with no
  decision, `#study-problems`, `#build-cleanup`, `#sserver-watch`, `#outside-reach`,
  `#ref-inventory`, the project's judgement of a study's outcome in `RunOutcome`, and
  `Comparator.report_facts`. Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md` and
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`; the leads of
  `issue@ventus@run-record-and-provenance`, `issue@ventus@checks-and-references`,
  `issue@ventus@campaign-report`, `issue@ventus@graph-engine-and-local-executor`,
  `issue@ventus@detach-stop-resume`, `issue@ventus@scheduling-policy`,
  `issue@ventus@cluster-executor` and `issue@ventus@history-and-approval-server`. Each is a part of
  the design document with a proposed destination, not yet a ruled one.
- The same comparison judged some concepts not needed in ventus, each because the earlier tool's
  core did what ventus leaves to a task or to the project: `StudySpec.source_dir`, since its core
  copied a study; the leaf name of a study, which served the TRUST backend's file names only;
  `Artifact.content`, since a task can write the file; extractors and `#extractor-isolation`, since
  a case is a task in ventus; `#resources-kind`, since ventus records each task's timings;
  `#comparison-context`, which served one comparator; and the process group of a backend's own step,
  since no long work runs inside a backend. Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`; `milestone@plans@backend-protocol`
  #heavy-work-as-tasks. A judgement of the comparison, not a ruling; the inventory sorts them.

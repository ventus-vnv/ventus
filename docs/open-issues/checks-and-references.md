---
kind: todo
---
# No checks, verdicts or references exist yet

## Summary

Design how each artifact is checked against its reference or a criterion, how a study's verdict follows, what a reference is and how it enters a run, and the contract of a kind of artifact.

## Details

### What

Each artifact a study declares, an output its project backend declares for checking, has a kind. Its check compares it with the matching artifact of a reference, or judges it by a criterion the project declares; the comparison is exact unless the project declared a looser one; the record names what was compared, the comparison, its version and its options. A study's verdict follows from its checks. This item designs:

- the contract of a kind of artifact: its comparisons, their defaults and options, and how a kind reaches the report's display, which `issue@ventus@campaign-report` uses; how a kind is adapted, as the third role of the protocol, is decided in `milestone@plans@backend-protocol` (#comparator-role), and this item builds on that answer;
- the verdict rule, including an artifact missing on either side, and roles such as the earlier tool's decisive and context artifacts;
- optional artifacts, whose absence from a campaign does not fail its verdict;
- the kind of artifact with criteria that the owner described in `issue@ventus@goal-strict-verdicts`;
- what a reference is, how its artifacts are matched to the campaign's, and how it is copied into the run so that the record stays self-contained: a first version takes an earlier campaign of ventus, and the question also covers a reference that a project's own backend supplies, such as its old outputs, those of the earlier tool included (`design@ventus@no-reader-for-earlier-tool-records`).

Two readings of `goal@strict-verdicts` that the verdict rule needs are put to the owner, and await the owner's word. They were raised by the review of `milestone@plans@backend-protocol`, whose protocol has the same shape under either reading:

- Q1: may a project backend derive an artifact's declared comparison from a campaign option set with `-o`? The default: yes, since the project backend speaks for the project and its declaration per artifact is a declaration, with both the option's value and the declared comparison recorded. The rival: a campaign option never changes a declared comparison.
- Q2: does a study that the project backend skips count as part of the campaign, so that its declared artifacts are missing and fail the verdict unless declared optional? The default: yes, by the goal's words that a result missing from the campaign "fails the verdict, unless the project declared it optional". The rival: a skipped study is outside the campaign, and is shown with its reason.

The split spec has no thread on comparison. The main open questions are the ones above, and which kinds and comparisons ventus ships first.

The owner stated that ventus is aimed mainly at numerical simulation without being limited to it, and that this can drive which kinds of artifacts and comparisons ventus itself adds over time, such as ones for standard simulation formats like CGNS or MED, used around TrioCFD. This is a statement of direction, not a plan.

Results the earlier tool wrote enter a campaign of ventus only as a reference brought by a project's own backend (`design@ventus@no-reader-for-earlier-tool-records`); this item writes no such backend (`instructions@consumer-projects`). The contracts it designs are a first shape, which later items may change (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: `#kind-registry`, `#declaration-comparator`, `#artifact-identity`, `#missing-side`, `#verdict-rule`, `#compare-as-step`, `#text-viewer`, `#resources-kind`, `#ref-sources`, `#ref-inventory`, `#ref-snapshot`; its criterion `core-agnostic`, which `goal@easy-adaptation` contradicts; its modules `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/kinds/`, `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/comparing.py` and `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/reference.py`; and its open issue `comparators-beyond-pixels`. The module of its TrioCFD backend that supplies references, `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/trust/reference.py`, is an input to read, nothing more.

It depends on `milestone@plans@backend-protocol` and `issue@ventus@run-record-and-provenance`.

### Why it matters

A verdict is what a campaign is for. This item serves `goal@strict-verdicts`, which forbids a check looser than declared and passes over no missing result, `goal@traceable-verdicts`, which asks that each check be named well enough to reproduce, `goal@durable-record`, since a reference copied into the run keeps the record self-contained, and `goal@easy-adaptation`, whose third axis is a kind of result.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

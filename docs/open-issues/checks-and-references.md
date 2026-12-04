---
kind: todo
---
# No checks, verdicts or references exist yet

## Summary

Design how each artifact is checked against its reference or a criterion, how a study's verdict follows, what a reference is and how it enters a run, and the contract of a kind of artifact.

## Details

### What

Each artifact a study declares, an output its project backend declares for checking, has a kind. Its check compares it with the matching artifact of a reference, or judges it by a criterion the project declares; the comparison is exact unless the project declared a looser one; the record names what was compared, the comparison, its version and its options. A study's verdict follows from its checks. This item designs:

- the kinds of artifacts ventus provides and their comparators, which belong to ventus alone: a project brings none, and the protocol has no comparator role (`design@ventus@builtin-comparators-only`); the contract of a kind, what its comparators hold to, their options, and how a kind reaches the report's display, which `issue@ventus@campaign-report` uses; and the built-in comparisons, whose properties `design@ventus@comparators-in-core`, `design@ventus@comparison-as-task`, `design@ventus@comparison-on-paths`, `design@ventus@one-sided-check`, `design@ventus@display-at-check`, `design@ventus@identity-in-core`, `design@ventus@comparison-depends-on-declaration` and `design@ventus@comparison-reports-unchosen-facts` decide;
- the verdict rule, including an artifact missing on either side, and roles such as the earlier tool's decisive and context artifacts;
- optional artifacts, whose absence from a campaign does not fail its verdict;
- the kind of artifact with criteria that the owner described in `issue@ventus@goal-strict-verdicts`, and the `verdict` kind, whose contract `design@ventus@project-verdict-kind` leaves to this item;
- what a reference is, how its artifacts are matched to the campaign's, and how it is copied into the run so that the record stays self-contained: a first version takes an earlier campaign of ventus, and the question also covers a reference that a project's own backend supplies, such as its old outputs, those of the earlier tool included (`design@ventus@no-reader-for-earlier-tool-records`).

Two readings of `goal@strict-verdicts` that the verdict rule needs are put to the owner, and await the owner's word. They were raised by the review of the design of the backend protocol, and the protocol (`register@protocol@design`) has the same shape under either reading:

- Q1: may a project backend derive an artifact's declared comparison from a campaign option set with `-o`? The default: no, a campaign option set with `-o` never changes a declared comparison, since a campaign option set by `-o` is no declaration for an artifact, the argument by which `design@ventus@comparison-depends-on-declaration` rules out a comparator's campaign options. The rival: yes, since the project backend speaks for the project and its declaration per artifact is a declaration, with both the option's value and the declared comparison recorded.
- Q2: does a study that the project backend skips count as part of the campaign, so that its declared artifacts are missing and fail the verdict unless declared optional? The default: yes, by the goal's words that a checked result missing from the campaign "fails the verdict, unless the project declared it optional". The rival: a skipped study is outside the campaign, and is shown with its reason.

Two readings of `goal@strict-verdicts` that this item builds on are decided, as design heads of the root: `design@ventus@checks-selected-per-study` and `design@ventus@campaign-selection-decides`.

The split spec has no thread on comparison. The main open questions are the ones above, and which kinds and comparisons ventus ships first.

The owner stated that ventus is aimed mainly at numerical simulation without being limited to it, and that this can drive which kinds of artifacts and comparisons ventus itself adds over time, such as ones for standard simulation formats like CGNS or MED, used around TrioCFD. This is a statement of direction, not a plan.

Results the earlier tool wrote enter a campaign of ventus only as a reference brought by a project's own backend (`design@ventus@no-reader-for-earlier-tool-records`); this item writes no such backend (`instructions@consumer-projects`). The contracts it designs are a first shape, which later items may change (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: `#kind-registry`, `#declaration-comparator`, `#artifact-identity`, `#missing-side`, `#verdict-rule`, `#compare-as-step`, `#text-viewer`, `#resources-kind`, `#ref-sources`, `#ref-inventory`, `#ref-snapshot`; its criterion `core-agnostic`, that kinds, comparators and viewers belong to the earlier tool, `vnv`, and that a backend only declares artifacts, which `design@ventus@builtin-comparators-only` follows; its modules `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/kinds/`, `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/comparing.py` and `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/reference.py`; and its open issue `comparators-beyond-pixels`. The module of its TrioCFD backend that supplies references, `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/trust/reference.py`, is an input to read, nothing more.

It depends on `register@protocol@design` and `issue@ventus@run-record-and-provenance`.

### Why it matters

A verdict is what a campaign is for. This item serves `goal@strict-verdicts`, which forbids a check looser than declared and passes over no missing result, `goal@traceable-verdicts`, which asks that each check be named well enough to reproduce, and `goal@durable-record`, since a reference copied into the run keeps the record self-contained.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

### Leads from the design of the backend protocol

- Premortem cause 1 of the design of the backend protocol: byte identity becomes the reason
  projects declare loose comparisons everywhere; many artifacts hold dates, so a project declares a
  loose comparator on most of them and strictness is lost in practice. Source: the section
  "Premortem" of the design of the backend protocol, cause 1, on `design@ventus@identity-in-core`.
  It was judged when that design landed and not written as a tripwire; it stays here as a cause.
- The earlier tool made its archive an attachment, never compared, because a `.tgz` records its
  members' modification times and its bytes differ on every run: declared as a compared file it
  added "1 changed" to every otherwise identical study, measured once on an identical mock study as
  "changed: 954 B -> 940 B" (`#archive-attached`). Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 234 to 244 on `next`. Under
  `design@ventus@identity-in-core` an artifact with no declared comparison is compared as byte
  identity; `design@protocol@study-attachments` gives such files
  a place no comparator checks, and this item's verdict rule leaves them out.
- The earlier tool declared an artifact not produced with its reason, so that its comparison said
  `not_generated` instead of reading the artifact as removed (`#generation-failure`); a failed study
  was still compared, its decisive artifacts often not generated, and its verdict stayed `failed`
  (`#failed-viewed`). Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 362 to 365
  and line 1041 on `next`. `design@protocol@not-produced-declared` lets an artifact carry "not
  produced" with its reason; this item decides the status it gives and how it
  enters the verdict.
- The earlier tool's comparators accepted no file for one side; an added, removed or not generated
  artifact was still shown, against an empty side. Its argument: the status is the comparison
  layer's, since a comparator sees two paths and not why one is missing, so a comparator's own
  verdict on a one-sided comparison was not recorded (`#missing-side`). A run without reference ran
  the same comparison with no reference, every artifact `added` (`#view-dir`). Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 1278 to 1301, 1303 to 1307 and 343 on
  `next`. `design@ventus@one-sided-check` lets a comparison take either side absent, a property of
  ventus's built-in comparisons; this item decides what verdict a one-sided comparison may give,
  against `goal@strict-verdicts`.
- The earlier tool had no check of one artifact by a criterion, and recorded it as missing: "the
  criteria and verdicts of the study methodology: a study's own statement of what it checks, and
  whether that check passes". Source:
  `path@elsewhere@tools/vnv-pipeline/open-issues/comparators-beyond-pixels.md`, lines 22 to 23 on
  `next`. `design@ventus@one-sided-check` lets a comparator of ventus declare
  that it can judge one side alone, which is how the owner's kind with criteria, recorded in this
  entry, can be checked with no reference.
- In the earlier tool a reference adapter also returned the entries of a reference that no current
  study matched, and the names several studies would match, which were never matched by guess; at
  creation the campaign listed each group, and its reference inventory held the full lists
  (`#ref-inventory`). Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 1218 on
  `next`; `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`, lines 134 to 147.
  `project/reference` answers per study, so it cannot list entries that match no study. The need is
  not established by a goal: `goal@strict-verdicts` shows an artifact missing on either side, and
  whether a study absent from the campaign counts is the reading of Q2 in this entry. This item
  decides whether a project backend can report them.
- The earlier tool recorded as a problem of a study, not a failure, a step that did not finish
  without making a result wrong, such as a failed archive step: "a missing archive would hide a
  changed report" (`#study-problems`). Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`,
  line 738 on `next`. No message says whether a failed task of a study fails the study; the need is
  not established by a goal, and the verdict rule this item designs decides whether a task can fail
  without failing its study.

### Leads from the discussion of the shared service

The second design discussion of the backend protocol removed the comparator role from the protocol
and set `goal@shared-service`; its decisions are heads of the root design home, cited below.

- The built-in comparisons, which this item builds, are decided by heads of the root design home,
  each with its argument and its nearest rival: `design@ventus@comparators-in-core`,
  `design@ventus@comparison-as-task`, `design@ventus@comparison-on-paths`,
  `design@ventus@one-sided-check`, `design@ventus@display-at-check`, whose assumption on Chromium
  and `file://` the report item checks, `design@ventus@identity-in-core`, with premortem cause 1
  above, `design@ventus@comparison-depends-on-declaration` and
  `design@ventus@comparison-reports-unchosen-facts`. A comparison's result file holds a
  verdict, a summary and a display; its format is this item's.
- The `verdict` kind is `design@ventus@project-verdict-kind`; its contract is this item's.
- An unknown kind or comparator is refused at its declaration: the earlier tool refuses "an unknown
  kind, comparator or option" (`path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 1458 on
  `next`). Under `design@ventus@builtin-comparators-only` a project declares only kinds and
  comparators of ventus, so such a declaration can be refused before any comparison runs.
- The earlier tool's set of kinds is closed, each with its comparators, and "A kind belongs to
  `vnv`, never to a backend": `pdf` with `pixels`, `text` with `lines`, `resources` with `ratios`,
  `file` with `bytes`, which cover what TrioCFD's backend declares today, its report, its decks and
  its timings. Its recorded gaps: a comparator per image embedded in a PDF, numerical comparators on
  the data behind each figure, such as tables of numbers, and "the criteria and verdicts of the study
  methodology", a study's own statement of what it checks. Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 1428 to 1450 on `next`;
  `path@elsewhere@tools/vnv-pipeline/open-issues/comparators-beyond-pixels.md`, lines 16 to 23 on
  `next`. Which kinds ventus ships first is this item's question.
- Cause P2 of the premortem of the design of the backend protocol: projects push every format
  upstream, and the kinds of ventus become a maintenance load. It arrives as requests; this item
  states a bar a kind meets to be admitted. Source: the section "Premortem" of the design of the
  backend protocol, P2.
- Cause P3: projects route most checks through the `verdict` kind, which hides comparisons from
  "compares any two" of `goal@campaign-history`. It was judged when the design of the backend
  protocol landed and not written as a tripwire on `design@ventus@project-verdict-kind`; it stays
  here as a cause, and this item designs the kind's contract. Source: the section "Premortem" of
  the design of the backend protocol, P3.

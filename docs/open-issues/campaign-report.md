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
- how a comparator of ventus supplies its display, under the contract of `issue@ventus@checks-and-references`, which designs ventus's comparators, a project bringing none, and its display is written into the record as static files when the check runs, as `design@ventus@builtin-comparators-only` and `design@ventus@display-at-check` decide;
- how the report updates during a campaign without a server that the running campaign owns (the earlier tool's `#two-servers`);
- what it shows of how each verdict was reached.

The report is a first shape; later items, such as `issue@ventus@history-and-approval-server`, may change it (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: its renderer, `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/render/`; `#rendered-report`, `#report-shape`, `#filter`, `#stable-controls`, `#refused-document`, `#failed-viewed`, `#diff-viewer`, `#two-servers`; and its criterion `opens-without-env`, as the split spec names it.

It depends on `issue@ventus@run-record-and-provenance` and `issue@ventus@checks-and-references`.

### Why it matters

Until a report exists, no user can read what a campaign found. It serves `goal@durable-record`, which asks that the report open with no server and without the project's environment, `goal@early-results`, which asks that a user learn early how much is failing, `goal@traceable-verdicts`, since the report is where a verdict says how it was reached, and `goal@strict-verdicts`, which asks that a missing result be shown, never passed over.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

### Leads from the design of the backend protocol

- A skipped study is shown in the record and the report with its reason
  (`design@protocol@backend-diagnostics`); how the report displays it, and whether it shows as a
  verdict of its own or a failure, which the verdict rule of `issue@ventus@checks-and-references`
  decides, are this item's.
- The argument of `design@ventus@display-at-check` rests on an assumption no one measured: that
  Chromium refuses `fetch` of `file://` URLs by default, so a report opened from disk cannot load
  result files. Source: `design@ventus@display-at-check`, which leaves the check to this item. If
  the assumption is false, a viewer run when the report is viewed becomes possible again, and the
  decision is argued again.
- In the earlier tool, a comparator gave the report facts beyond its verdict: a timing marker such
  as `slower` and a compute-time ratio on the study's line, read through `Comparator.report_facts`.
  Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 1394 to 1398 on `next`;
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/kinds/__init__.py`, lines 205 to 210 and 284
  to 287. Under `design@ventus@display-at-check` and
  `design@ventus@comparison-reports-unchosen-facts`, properties of ventus's built-in comparisons, a
  result file holds a verdict, a summary and a display, and the facts the comparison depends on and
  its comparator cannot choose, such as an external tool's version. It served the earlier tool's
  `resources` kind alone; whether a comparator gives the report any other fact is this item's
  question of what it shows of how each verdict was reached.
- The earlier tool let a project explain a study that ended badly: TrioCFD's backend wrote that
  `Run_fiche` exited 0 with no report, or "exit 255 and no build/: Sserver refused the form or was
  unreachable", kept as the study's message. Source:
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/trust/backend.py`, lines 146 to 158;
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/model/records.py`, line 569. The protocol has
  no channel for such a message: warnings travel only beside an artifact. The need is not
  established by a goal; this item and the run-record item decide whether the report shows a
  project's explanation of a failure.
- The earlier tool listed a study's attachments, its log and its archive among them, and linked the
  raw files from the study viewer; an attachment not produced was shown as a problem
  (`#attachment-failure`, `#study-problems`). Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 209, lines 351 to 359 and lines 963 to
  965 on `next`. `design@protocol@study-attachments` adds attachments to `project/artifacts`; this
  item lists and links them, the logs of a failed study included.
- In the earlier tool a failed study had its viewer: "Its artifacts, the task list and the log are
  what explains the failure"; it showed `failed` as its verdict (`#failed-viewed`). A one-sided
  section, added, removed, not generated or with no reference, named its status and the side it
  lacked, and a run without reference showed every artifact against an empty side (`#missing-side`,
  `#view-dir`). Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 1041 to 1048, 1278
  and 343 on `next`. `design@protocol@not-produced-declared` has a failed study's artifacts
  declared, and `design@ventus@one-sided-check` gives an artifact with one side absent a display;
  this item shows them.
- The earlier tool recorded a study's problems and let the study keep its verdict, arguing that "the
  report, not the runner's log, is where a campaign is read" (`#study-problems`). Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 738 to 759 on `next`. Whether a failed
  task that touches no artifact is a problem of its study or its failure is open; this item decides
  how the report shows it.
- The earlier tool listed, at creation, the studies whose files name the clone or the TRUST
  installation, never blocking them (`#outside-reach`). Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 459 on `next`;
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`, line 245;
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/trust/backend.py`, lines 77 and 333
  to 336. In the protocol a warning travels beside an artifact, and `project/studies` carries a skip
  reason, not a warning. The need is not established by a goal; a study-level warning would carry
  such a report if a project wants one, and the report would show it.
- The earlier tool showed the coverage of a reference: entries no current study matches, and names
  several studies would match (`#ref-inventory`). Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 1218 on `next`. `project/reference`
  answers per study and cannot report them; the checks item decides whether a project backend can,
  and this item whether the report shows them.

### Leads from the discussion of the shared service

The second design discussion of the backend protocol removed the comparator role from the protocol
and set `goal@shared-service`; it parked one thread that bears on this item.

- Displays a project ships as data, such as a chart specification over a table artifact, which
  ventus renders with no project code run, are parked until this item designs the report's
  displays. Their purpose: a project shows data in a chart of its own, such as a
  convergence curve on log axes or a probe's profile against experimental points, with no new code
  in ventus. Their costs: the specification format becomes an interface that projects consume; the
  renderer is embedded in every report, so that it opens with no server (`goal@durable-record`); a
  renderer such as Vega can fetch remote data, so it is configured to refuse that; and such a
  display only displays, it never compares and gives no verdict. The owner judged it useful and
  asked that it wait until much later, not as a priority, unless the session judged it important to
  consider in early designs, which the session did not. Source: the parked thread on declarative
  displays of the design of the backend protocol.

---
kind: todo
---
# No history of campaigns and no approval of results exist yet

## Summary

Design how a project keeps the campaigns it chooses, compares any two, shows each study's history over time, and collects people's approval of results.

## Details

### What

Beyond one campaign, the people of a project keep some campaigns, compare two of them, follow each study's declared results over time, and approve results, a study as a whole or one checked result at a time. This item designs and builds that. The owner sketched an architecture for it, a permanent server that campaigns report to, with prior art the owner named; the sketch and its hedges are in `issue@ventus@goal-campaign-history`, and are not decided design.

The main open questions are the ones the sketch leaves: whether a server is the shape, and which existing system it reuses; identity management; how a campaign reports to it while keeping its full record locally; where approval states live and how a campaign's record may carry a copy of them; how a campaign joins the timeline of a project's history or stays a side campaign; and the prior art that a survey of this project would read.

It builds on the record, the checks and the report as they stand, and may change them (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: `#save-step` and its module `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/save.py`; `#two-servers`; and its open issues `archive-server`, `run-comparison-gate` and `dry-run`.

It depends on `issue@ventus@run-record-and-provenance`, `issue@ventus@checks-and-references` and `issue@ventus@campaign-report`.

### Why it matters

It serves `goal@shared-service`, one deployment serving many projects and their people, `goal@campaign-history`, the campaigns a project keeps, compared and shown over time, and `goal@human-approval`, the approval of results kept and shown in that history. It also bears on `goal@durable-record`: a campaign that reports to a server still keeps a record complete without it, and a copy the server received only in part is shown as incomplete.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

### Leads from the design of the backend protocol

- Premortem cause 9 of `milestone@plans@backend-protocol`: a project renames its studies and their
  history breaks. Source: `milestone@plans@backend-protocol`, section "Premortem", cause 9, on
  #study-selection, which keys a study's history and approvals by its identity, stable from one
  campaign to the next. The milestone leaves the cause to this item.
- The options a campaign resolved, such as which build of a project's program it ran, are recorded
  in the run, and tell two compared campaigns apart. Source: the third record search of
  `milestone@plans@backend-protocol`, its verdict on `goal@campaign-history`;
  `milestone@plans@backend-protocol` #backend-options. Comparing two kept campaigns reads them
  beside each project version.
- `milestone@plans@backend-protocol` #one-sided-check lets a comparison take either side absent, a
  property of ventus's built-in comparisons since that milestone's second discussion, which a
  comparison of two kept campaigns meets when a study or an artifact exists in one only. The earlier tool showed such an artifact against an empty side, and kept its status, `added`
  or `removed`, as the comparison layer's, since a comparator sees two paths and not why one is
  missing (`#missing-side`). Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 1278
  to 1301 on `next`.
- In the earlier tool a reference adapter also returned the entries of a reference no current study
  matched, and the names several studies would match (`#ref-inventory`). Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 1218 on `next`. Comparing two kept
  campaigns meets the same lists, studies kept in one campaign only; `project/reference` answers per
  study and cannot report them.
- The earlier tool kept a study's attachments, its log and its archive, with the saved run, linked
  and never compared (`#archive-attached`, `#attachment-failure`). Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 209 and 234 to 244 on `next`.
  `milestone@plans@backend-protocol` #study-attachments puts attachments in `project/artifacts`; a
  campaign kept by this item keeps them, and none of them enters a comparison between two campaigns.

### Leads from the discussion of the shared service

The discussion that set `goal@shared-service` and reworded `goal@easy-adaptation`, in the commit
"Record the goal review of the shared service, with the goals the owner ruled" and its follow-up.

- The owner ruled that running a public hosted instance, with quotas and paid subscriptions, is the
  owner's plan, undecided, and not a goal of the software; the software is built so that such an
  instance is possible. The owner reported wanting, where it is feasible, a project to store its
  data in a storage location of its own, the service only displaying it: the goal admits it and
  requires nothing of it.
- Only the ventus runner uploads to the service, started by CI or by hand with a token given as a
  secret. No upload interface documented for other tools, over a documented one: the owner ranked
  the cost of a second product, whose upload format would be a public interface, above the cost of
  no tool but the runner using the service as documented, which no goal ranks. An upload interface
  that exists stays usable, outside the documented use.
- The service starting a campaign, for instance through a CI pipeline, is admitted by the goal and
  not asked for.
- No project code runs on the service: kinds and comparators belong to ventus, so the service can
  compare any two kept campaigns (`goal@campaign-history`). The design head that states it is
  written at the harvest of the slice #one-role-per-process of `milestone@plans@backend-protocol`,
  under #builtin-comparators-only; ventus's comparators are a library that the service links
  (#comparators-in-core).
  Comparators of a project compiled to WebAssembly and run in a sandbox on the service are parked,
  to be raised again where a project's data fits no built-in kind and reducing it locally loses a
  comparison the project needs; the owner reported, unsure, having already built MED for
  WebAssembly, not established.
- In the earlier tool, "a stored result is read only by the comparator, at the version, that wrote
  it" (`path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 1481 on `next`). A service that
  upgrades its comparators meets this on every stored comparison. The earlier tool also refused an
  archive server built before the shape of a campaign's data had settled (same file, lines 77 to
  80): the owner ruled that this item comes after `issue@ventus@generic-study-backend`, once a local
  campaign runs end to end.
- A campaign cut by the storage bound, or by a failure, while it reports: the owner suggested that
  ventus may need to retry the upload of a finished campaign's results, to complete the service's
  copy.
- Removal: the owner reported that the GDPR requires that a project's data can be deleted, a legal
  premise not checked against the regulation's text. Apart from it, the owner required that a
  removal is confirmed before it happens, and approved the session's default, G5 of the goal
  review, that the confirmation is a decision of this item's design, not part of a goal. Erasing a person's data
  removes who approved, not the approval state, which `goal@human-approval` keeps as long as its
  campaign.
- A prior-art survey is the first step of this item: Bencher, Codecov and Sentry (one codebase
  hosted and self-hostable, uploads from CI with tokens), Visual Regression Tracker, conbench and
  Argos, on tenancy, upload authentication, storage and quotas, and how a hosted tier is bounded.
  The session named Bencher from memory as the closest, a self-hostable Rust service with a hosted
  tier: not established.
- ventus never deletes a local record by itself: a local record belongs to whoever ran the
  campaign. Source: the session's default for F5.2 of the goal review, approved by the owner in
  answer G7; `goal@campaign-history` carries the default's other two parts, that an erasure holds
  where it was made and that no retry of an upload brings back a removed part. Beside it, a case the
  owner's statements do not cover, raised in round 5 of the goal review under F5.3: a project that
  sets ventus to delete its local records once they are reported, to save the disk of a CI runner.
  Whether a setting of the project may do so is this item's design.
- The session's assessment of a service's feasibility, from its own knowledge and not checked
  against any source, in discussion 2, round 1: identity delegated to an OIDC provider, such as
  GitLab, GitHub or a Keycloak instance, with no password stored; per-project API tokens for
  uploads from CI, as Codecov and Sentry use; an S3-compatible object store, with quotas counted per
  project. It placed with a public hosted instance, not with the software, the duties of a host of
  uploaded content (notice and action under the EU's Digital Services Act, the GDPR for accounts),
  billing (a legal entity, VAT and a payment provider), and the operation of backups, patches and
  uptime. The prior-art survey that is this item's first step checks it.
- The owner described artifacts, in answer G2 of the goal review, as data of kinds ventus knows,
  which ventus compares and sends to the shared service when asked. `goal@shared-service` says the
  service receives what a campaign reports, which may be wider, such as the logs and the
  attachments the record keeps. Which outputs of a campaign it sends is a question for this item's
  design.
- Displays that a project ships as data, such as a chart specification rendered by ventus with no
  project code run, are parked until the report's displays are designed, in
  `issue@ventus@campaign-report`.


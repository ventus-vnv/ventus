# Goal review: the shared service, and the end of a project's own kinds of results

The record of a goal-setting batch of more than three goals, kept as
`skill@knowledge-architect-goal-setting@whole-set-review` says. The commit that writes the goals the
owner ruled last, or a later commit of the same branch, deletes it.

## The batch

The goals home `register@goal` of this branch's working tree holds the drafts. Five items:

| item | source |
| --- | --- |
| the head's definition of a backend, without "a kind of result" | follows from the owner's statements S5 to S7 and S11 |
| `goal@easy-adaptation`, reworded: a project and computing resources only | the owner's statements S5 to S8, S11, and S15 for "which results they produce" |
| `goal@shared-service`, new | the owner's statements S1 to S4, S9, S10, S16 and S17 |
| `goal@campaign-history`, reworded: the managers of a project remove kept campaigns or parts of one | the owner's statement S17, and the session's default to G5, which the owner approved |
| `goal@durable-record`, reworded: a record is complete save the parts removed, shown as removed | the owner's statement S17, and the session's default to G5, which the owner approved |

## The owner's statements, verbatim

S1 to S17 are quoted in full in the working files of the rounds; those the answers below rest on are
quoted with their question.

- S1: "the server would be a deployable instance, kinda like gitlab, where you can have users, groups and projects."
- S2: "It would be able to receive artefacts and other data from in progress local validation runs. The goal is not that this server manages starting a job, I'd leave that to ci on gitlab or manual cli, or other tools. It only needs to be able to receive, archive, display, and gather approval. A local run only sends to a server instance if given address and credentials."
- S3: "The goal is to be able to have a showcase deployed instance that public users can use to archive validation artifacts of their projects, with limited storage size, and maybe the ability to take a subscription for more (or register their own storage location and have the server handle only visualisation, if doable)."
- S5 to S7: custom comparators "are not truly needed"; a project's own classifier is applied "locally in the backend of the project", its result registered "as a boolean verdict or other artifacts"; "getting rid of the comparator backend option simplifies the project a lot, both server side and project side".
- S9: "I agree having an hosted-instance is not a goal of the software itself. [...] I want to build the project with this capability in mind, which is the server-tenancy thread. I think it might need to enter the goals in some way."
- S11: "The main point to take of this discussion is that we drop the plan for a custom comparator backend"

## Round 1

The reviewer read three items: the definition, `goal@easy-adaptation` with a paragraph stating that kinds,
comparisons and displays are ventus's own, and `goal@shared-service` with a sentence stating that the
service never starts a campaign or any of its work. Eleven findings: blocks 4, asks 6, minor 1;
contradiction 3, intent 6, settled 2.

Outcomes:

- F2.1, contradiction: the paragraph ruled out the WASM comparators and the declarative displays the
  owner had parked. Removed; put to the owner as G1.
- F2.2, F2.5, settled, and F2.3, F2.4, intent: the paragraph on a project's own check used "verdict"
  in a second sense and held a second intent. Removed: the head already defines a checked result as
  "judged by a criterion the project declares".
- F3.1, contradiction: receiving what a campaign reports while it runs (S2) was dropped. Restored.
- F3.3, F3.4, intent: the sentence on starting campaigns went beyond S2. Removed; put to the owner
  in G3.
- F3.2, F3.5, F3.6: put to the owner as G3 and G4.

## Round 2

Two findings, both on new wording: F2.6, blocks, contradiction, the exclusion of project comparators
leaving the goals; F2.7, asks, intent, the reading of "what they produce". No `blocks` finding on old
wording: the rounds stopped, and both went to the owner, as G1 and G2.

## Round 3

After the owner's answers to G1 to G4. Eight findings, all on new wording: F3.7, blocks,
contradiction, the deletion of "part of their past records" narrowed to whole campaigns; F3.8 to
F3.13, asks, intent; F3.14, minor, settled, the deletion clause belonging with the goals on keeping.
The rounds stopped; the findings went to the owner as G5, and the batch moved into the tree, with
`goal@campaign-history` and `goal@durable-record` added to it.

## Questions put to the owner

- G1 (F2.6): is the exclusion of a project's own comparators a goal, a scope binding outright, or a
  design head, reopened by a better argument? The session's default: a design head, argued from
  `goal@campaign-history`'s "compares any two". The owner: "A agreed on design head."
- G2 (F2.7): does "what they produce" mean that ventus adapts to compare a project's own outputs
  (A), or which results a project produces, converted to ventus's kinds by its backend (B)? The
  owner: "B reading B. If you ask that, it means there is still confusion in our goals between
  "results"/"outputs" of a project, which are anything a project or its backend may produce, versus
  "artifacts", which are data of fixed kinds that ventus knows about, and that projects/backend
  produces and declare to ventus, so that ventus compares them, and sends them to the shared service
  if asked to. Artifacts are a subset of the results/outputs of a project."
- G3 (F3.2, F3.4, F3.5): storage held outside the service, and the service starting campaigns, left
  admitted; reading without an account made part of the goal. The owner: "C. agreed on all 3, F3.2
  and F3.4 stay admitted, F3.5 as a part of the goal."
- G4 (F3.6): at its storage bound, a project keeps nothing more, and nothing kept is dropped. The
  owner: "D. agreed, for feasibility reasons, storage cap is ranked above keeping history. Also, the
  goals about durable record must admit owners/managers of a project to delete part of their past
  records (under confirmation). It is something I had missed I think. Even gitlab/github  allow
  deleting a project to an owner. And RGPD would require it in any case."
- G5 (F3.7 to F3.13): parts of a campaign may be removed, shown as removed, which rewords
  `goal@campaign-history` and `goal@durable-record`; a retention rule of the managers admitted; a
  manager's removal prevails over another's choice to keep; a campaign reaching the bound while
  reporting is kept in part, shown as incomplete; the bound stops new data, not approvals or
  removals; "anyone" reads without an account; the confirmation of a removal is design. The owner:
  "agreed on all defaults here"

The legal premise of S17, that the GDPR requires a deletion, and the confirmation of a removal, go
to the design of the service, as premises the owner reported.

## Round 4

The reviewer read the five items in the tree. Four findings, all on new wording: F4.1, blocks,
contradiction, a campaign kept in part at the bound against `goal@durable-record`'s exception for
removed parts only; F4.2, asks, intent, whether a retention rule of the managers is a removal or the
service dropping what it keeps; F4.3, asks, intent, whether a removal erases; F4.4, asks, intent,
erasing a person's approval under the GDPR against `goal@human-approval`. No `blocks` finding on old
wording: the rounds stopped, the findings unrepaired, and went to the owner as G6.

- G6 (F4.1 to F4.4), the session's defaults: F4.1, `goal@shared-service` says that the campaign's
  own record stays complete where it ran, the service's copy alone shown as incomplete; F4.2, the
  service never drops on its own what it keeps, and a retention rule of the managers is their
  removal; F4.3, what is removed is erased, and the campaign it was part of shows that a part was
  removed; F4.4, `goal@human-approval` unchanged, and a person's erasure under the GDPR removes who
  approved, not the approval state, which is design. The owner: "F4.1: durable-record applies to
  fnished campaigns that could be reported in full only. And probably that ventus might need a way
  to retry upload of artifact from an already finished campaign, to recover in such a case (but
  this is not for goals, only a lead in some issue probably). F4.2 F4.3 F4.4 approved."

The retry of an upload from a finished campaign goes as a lead to
`issue@ventus@history-and-approval-server`.

## Round 5

The session wrote the defaults of G6 into the tree, its F4.1 default included, which the owner had
not approved: the owner's answer on F4.1 scopes `goal@durable-record` to campaigns reported in full.
Three findings, all on new wording: F5.1, blocks, contradiction, the draft drops that scope; F5.2,
asks, intent, whether an erasure reaches the copy where the campaign ran, and a later retry of an
upload; F5.3, asks, intent, the session's clause requiring the local record to survive. The rounds
stopped, and the findings went to the owner as G7, with the session's repairs: `goal@durable-record`
scoped to a record kept in full, the clause of F5.3 removed, and, for F5.2, an erasure that holds
where it was made and that no retry undoes. The owner: "F5.1 default, F5.2 default"

## Round 6

The reviewer read the batch with the repairs of G7. Six findings, all on new wording: F6.1, blocks,
contradiction, "holds where it was made" missing from `goal@campaign-history`; F6.2, blocks,
settled, "report" in two senses; F6.3 to F6.6, asks, intent: "finished" for a stopped campaign,
every partial copy shown as incomplete, what "until storage is freed" attaches to, and what "Its
report" refers to. They went to the owner as G8, with the session's repairs and defaults: the
removal erases it "there", wherever ventus keeps it for the project, and "nothing a campaign sends
afterwards" brings it back; a campaign that has ended, whether it ran to its end or was stopped;
every partial copy shown as incomplete; the bound's "until" attached to the keeping; the sentence on
a partial copy moved last. The session proposed to stop the rounds, the goals axis of the review
before the merge reading the final wording. The owner: "agreed to stop here. All items approved"

## Questions still open

None.

# Results, checked results and backends in the goals: drafting record

The record of one batch of reworded goals, drafted under
`skill@knowledge-architect-goal-setting@drawing-out-intent` during the design discussion of
`milestone@plans@backend-protocol`, after its round 14. The batch rewords more than three goals, so
its source marks, its rounds of review and the owner's rulings are kept here. It leaves with the
commit that writes the goals the owner ruled, or a later commit of the same branch.

## What started the batch

Two conflicts between the goals and the milestone's vocabulary, which the fourth record search of
the milestone graded `conflicts`, `goal-setting`, and the second review of the branch reported:

- the goals' head said "A study produces **results**. Each result is **checked**", while in round
  10 the owner said that a project backend checks a selected set of artifacts, not every result,
  and that the goals should keep a generic "result";
- the goals said "backend" in `goal@reuse-across-projects` and `goal@easy-adaptation` since the
  commit "Rename the programs ventus talks to from adaptations to backends", while the goal
  standard, rule 2 of `skill@knowledge-architect-goal-setting@goal-or-not`, asks that a goal name
  no part whose existence comes from a design choice. The merge-mode goals review of the branch
  reported this as F1 to F4, with the premise R2: whether the owner's round-9 word on "backend"
  covers the goals home.

## The batch as ruled

Seven goals or passages, each with its source mark. Only the words shown change; the rest of each
goal is unchanged.

| passage | as ruled | source |
| --- | --- | --- |
| the home's head, second paragraph | "A study produces **results**, its outputs. The project names, for each study, the results it expects and which of them are **checked**: each checked result is compared with the matching result of a **reference**, such as an earlier campaign, or judged by a criterion the project declares, such as an error bound. A study's **verdict** says whether its checked results pass their checks." | the owner's statement: round 10 and the answer to Q3; the wording proposed by the session after round 3, to repair K1 and K2 |
| `goal@strict-verdicts` | "A checked result agrees with its reference only when they are identical, unless the project declared a looser comparison for that result. A checked result missing on either side is shown, never passed over: …" | the owner's answer to Q3: the goal binds only the results the project selects for checking |
| `goal@traceable-verdicts` | "Every verdict says how each checked result was judged: …" | proposed by the session, from round 1's H3 and round 3's K2 |
| `goal@campaign-history` | "Beyond one campaign, ventus keeps the records of the campaigns the people working on a project choose to keep, …" | proposed by the session, from round 1's H4 and round 3's K1 |
| `goal@human-approval` | "… as a whole or one checked result at a time." | proposed by the session, from round 1's H5 |
| `goal@reuse-across-projects` | "A project brings its studies, how to find, prepare and run them, and which results they produce and which of them are checked." | proposed by the session, from round 1's H6; its "backend" kept on the owner's word of round 16 |
| `goal@easy-adaptation` | unchanged: "A backend needs no change to ventus, and can be written in any programming language." | its "backend" kept on the owner's word of round 16 |

## Readings agreed with the batch

The session's defaults on the readings the reviewer asked about, which the owner agreed in round
16. They are not words of the goals: each is recorded where the design that reads the goal is
planned.

- The project selects its checked results in what it declares for each study, not per campaign,
  and no campaign option removes a result from the checks (round 2's N3). Recorded in
  `issue@ventus@checks-and-references`.
- When the reference checked a result that this campaign no longer checks, the campaign's
  selection decides, and the result is shown as no longer checked, never dropped in silence (round
  1's S1). Recorded in `issue@ventus@checks-and-references`.
- A checked result is always among the declared results that `goal@durable-record` keeps in the
  record (round 2's N2). Recorded in `issue@ventus@checks-and-references`, for the run-record item
  it depends on.
- A log needs no change of the goals (round 1's H2): `goal@durable-record` names logs apart, and
  the goals ask nothing of a log that is not checked.

## The owner's statements, verbatim

Round 9 of the milestone's discussion, on the term for the programs ventus talks to:

> Is the term "adapter" one that someone with average background in software dev understand at a
> read ? I don't think so, I never met it before in such context. I'd keep backend everywhere. I
> only started using adapter by mimicing you, but I don't think it is a general term.
> FOr artefacts, kind backend reads poorly, but artefact backend or comparator backend looks clear
> to me. Or artifact provider.
> The lsp standard uses provider for these kind of things too.

Round 10:

> So you also changed the "artifact" term to "result" ? Result is too wide. The whole point here is
> that a project backend does not compare every result, but a selected set of artifacts of specific
> kinds and using specific comparators.
> I agree the goal should use a generic "result", but the design and the project should keep the
> "artifact" term, they are not the same.
> I would not use just "comparator backend", since the backend a project can provide cover 2 sets of
> distinct things: artefact kinds, and comparators, which can be added to either an existing
> artefact kind (builtin or not).
> An artefact kind always comes with at least one comparator kind though. Maybe it is right that
> what the project provide is always a comparator, and kinds are implicit  by what was provided in
> comparators. Since declaring a kind with no comparator makes little sense.

Round 11:

> agreed on these changes. The terminology I had in mind got lost when writing the goals, which we
> did in this session before compaction and designing this milestone.
> Probably happened because goal standard asks to use generic terms and avoid refering to design
> decisions.

Earlier, while the goals were set, recorded in `issue@ventus@goal-strict-verdicts`: the owner's
kind of result holding pairs of a criterion and a boolean outcome, which passes when true and is
still compared with earlier campaigns.

## Questions put to the owner, and the rulings

### Q3, put after round 14

As put:

> (A) No goal changes: in the goals, a result is already what a project declares for checking, and
> the rest are outputs; the design's artifact is how the protocol carries a result. (B) The goals
> change: a result is any output, and a project selects which ones are checked. The goals' head
> becomes "A study produces results, and the project declares which of them are checked; each
> declared result is checked: …". goal@strict-verdicts binds only declared results.

The owner's answer, round 15:

> Q3: I would go for B. Otherwise the goal is not clear enough I think

Decided: the goals change. A result is any output of a study, and the project selects which results
are checked; `goal@strict-verdicts` binds only the checked results. Option (A), no change of the
goals, is dropped.

### The draft of round 16

After round 3, the session put to the owner one message with five items: (1) the head's second
paragraph as ruled above; (2) `goal@strict-verdicts` as ruled above; (3) `goal@traceable-verdicts`
as ruled above; (4) "backend" in the goals, with two options, (a) the goals keep "backend", or the
replacement the round-3 draft proposed; (5) the readings above, and the rewordings of
`goal@campaign-history`, `goal@human-approval` and `goal@reuse-across-projects`, with the session's
defaults.

The owner's answer, round 16:

> I think the goals should use the backend term too. It is a term generic enough that it has a
> definition without this project existing, which is sufficient justification to use it here IMO.
>
> Agreed on the vocabulary changes for results and backends.

Decided:

- items 1, 2, 3 and 5: approved as drafted;
- item 4: option (a). The goals keep "backend" in `goal@reuse-across-projects` and
  `goal@easy-adaptation`. On the owner's ruling, "backend" is a generic term, with a meaning that
  holds without this project, so rule 2 of `skill@knowledge-architect-goal-setting@goal-or-not` is
  met in the owner's reading. The replacement of round 3, "a program that adapts ventus", is
  dropped, and with it round 3's P1 and P2.

## Rounds of review

Each round dispatched `agent@knowledge-architect-goal-reviewer` in its draft mode, fresh. From
round 2, a finding is sorted by the words it quotes: on old wording, the words the previous round
read and no repair changed; on new wording otherwise.

### Round 1: the head and `goal@strict-verdicts`

The version read: "A study produces **results**, its outputs, and the project **declares** which of
them are checked. Each declared result is **checked**: …", and "A declared result" twice in
`goal@strict-verdicts`.

| finding | rule | grade | route | outcome |
| --- | --- | --- | --- | --- |
| H1: "declares" made a defined term, while the goals use the word in other senses | 3 | blocks | settled | repaired in round 2: the defined term is "checked" |
| H2: whether a log is a result | 3 | asks | intent | put to the owner in round 16, item 5: logs need no change |
| H3: `goal@traceable-verdicts`, "how each result was checked", once results include outputs not checked | 3 | asks | intent | put to the owner in round 16, item 3: "how each checked result was judged" |
| H4: `goal@campaign-history` would keep every output of a kept campaign | 4 | asks | intent | put to the owner in round 16, item 5: "keeps the records of the campaigns" |
| H5: `goal@human-approval` would reach outputs not checked | 4 | asks | intent | put to the owner in round 16, item 5: "one checked result at a time" |
| H6: `goal@reuse-across-projects` would ask a project to name every output | 4 | asks | intent | put to the owner in round 16, item 5: "which results they produce and which of them are checked" |
| S1: which campaign's declaration makes a result bound, this one's or the reference's | 3 | asks | intent | put to the owner in round 16, item 5: the campaign's selection decides, and a result the reference checked is shown as no longer checked |

Counts: rule 3: 4; rule 4: 3. Settled 1, intent 6. Blocks 1, asks 6.

### Round 2: the head and `goal@strict-verdicts`

The version read: "A study produces **results**, its outputs, and the project selects which of them
are **checked**: each checked result is compared with …", and "A checked result" twice in
`goal@strict-verdicts`.

| finding | rule | grade | route | wording | outcome |
| --- | --- | --- | --- | --- | --- |
| N1: "checked" means both the check performed and the selection for checking | 3 | blocks | settled | new | repaired in round 3, then by the wording of round 16 |
| N2: whether the checked results are among the declared results `goal@durable-record` keeps | 3 | asks | intent | new | put to the owner in round 16, item 5: always among them |
| N3: whether the selection is the project's, or made per campaign | 3 | asks | intent | new | put to the owner in round 16, item 5: the project's, for each study; no campaign option removes a result |

Carried from round 1, not reported again: H2 to H6 and S1. Counts: rule 3: 3. Settled 1, intent 2.
Blocks 1, asks 2. On old wording: none.

### Round 3: the head, `goal@strict-verdicts`, and "backend" in two goals

The version read: "A study produces **results**, its outputs. The **checked** results are those the
project selects to be compared with … or judged by a criterion the project declares, such as an
error bound, whether or not the study produced them."; `goal@strict-verdicts` as in round 2; and the
replacement of "backend" by "a program that adapts ventus" in `goal@reuse-across-projects` and
`goal@easy-adaptation`, put to the owner as awaiting the owner's word.

| finding | rule | grade | route | wording | outcome |
| --- | --- | --- | --- | --- | --- |
| K1: "result" means both an output the study produced and an output selected that it may not have produced | 3 | blocks | settled | new | repaired by the wording of round 16: the project names, for each study, the results it expects, and "whether or not the study produced them" is gone |
| K2: "checked" names the selection in the head and the check performed in `goal@traceable-verdicts` | 3 | blocks | settled | new | repaired by the wording of round 16, item 3: "how each checked result was judged" |
| P1: in `goal@reuse-across-projects`, "a program" states the design's mechanism | 2 | asks | intent | new | dropped with the replacement, on the owner's ruling of item 4 |
| P2: in `goal@easy-adaptation`, as P1 | 2 | asks | intent | new | dropped with the replacement, on the owner's ruling of item 4 |
| C1: the replacement drops "backend" from the goals against the owner's round-9 word "backend everywhere" | contradiction (b) | blocks | contradiction | new | put to the owner in round 16, item 4: the goals keep "backend" |

Repaired in form by round 3, then made moot by item 4: the merge-mode review's F1 to F4. Carried:
N2, N3, S1, H2 to H6. Counts: rule 2: 2; rule 3: 2; contradiction 1. Settled 2, intent 2,
contradiction 1. Blocks 3, asks 2. On old wording: none.

### The stop

Round 3 reported three `blocks` findings, all on new wording, so the rule of step 4 of
`skill@knowledge-architect-goal-setting@drawing-out-intent` did not stop the rounds. The session
repaired K1 and K2 in the draft of round 16 and put C1 to the owner with it; no fourth draft-mode
round read that draft before the owner ruled on it. The wording of round 16 is therefore unreviewed
by a draft-mode round, and the goals axis of the review before the merge,
`agent@knowledge-architect-goal-reviewer` in its merge mode, reads it. That axis also judges again
whether "backend" in the goals meets rules 2 and 3, under the owner's ruling that it is a generic
term.

## Boundary blocks

From round 3's reviewer, for the passages that round read; the wording of round 16 changes the
head's selection sentence and adds the rewordings of item 5.

**The head.** Asks of future work: ventus checks the results a project selects; a study's verdict
covers those checked results, including those the study did not produce. Requires: a way for a
project to select results for checking, made apart from what a run produces; a verdict reached on
every checked result, produced or not (case: #artifacts-after-failure of
`milestone@plans@backend-protocol`). Admits: outputs never checked, such as attachments; a checked
result both judged by a criterion and compared with a reference; a result judged with no reference.
For information: a study with no checked result. Rules out: a verdict that depends on a result not
selected; ventus checking every output by default; a verdict that ignores a selected result because
it was not produced. Siblings touched: `goal@strict-verdicts`, `goal@traceable-verdicts`,
`goal@campaign-history`, `goal@human-approval`, `goal@durable-record`, `goal@reuse-across-projects`,
`goal@easy-adaptation` ("a kind of result" now also covers outputs never checked, admitted).

**`goal@strict-verdicts`.** Asks of future work: no check of a checked result is looser than the
project declared; a checked result missing from the campaign fails the verdict unless declared
optional; one missing from the reference is shown as new. Requires: identity as the default
comparison; a selected result not produced is shown and fails the verdict; a checked result with no
reference side is shown. Admits: any looser comparison the project declares; outputs not selected,
neither checked nor shown; the owner's kind with criteria. Rules out: a comparison looser than
declared, a comparator backend's campaign option included; a missing checked result passed over.
For information: a skipped study's checked results, which Q2 of
`issue@ventus@checks-and-references` holds for the owner.

The rewordings of `goal@traceable-verdicts`, `goal@campaign-history`, `goal@human-approval` and
`goal@reuse-across-projects` narrow each goal to the checked results or to the record, in the
direction rounds 1 and 3 reported; no reviewer round wrote a boundary block for them.

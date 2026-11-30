# Initial goals of ventus: drafting record

The record of the first batch of goals of ventus, drafted in docs/goals.md of the working tree. It
leaves with the commit that writes the goals the owner rules last.

## Sources of each goal

| goal | source |
| --- | --- |
| head of the home | its first sentence the owner's statement in the answer to G4; the definitions proposed, a check and a verdict reworded by G23 |
| `goal@reuse-across-projects` | the owner's statement 2, refining `project-agnostic` of the TrioCFD spec `task-graph-core.md`; reworded by G4 and G22 |
| `goal@easy-adaptation` | the owner's statement 2, refining `easy-backends` of the same spec; kinds and comparisons of a project's own from statement 4; G6, G7 |
| `goal@strict-verdicts` | proposed from vnv-pipeline's `strict-default` and `presence-visible`, approved in statement 3; G8, G23 |
| `goal@traceable-verdicts` | proposed from vnv-pipeline's `comparison-traceable`, approved in statement 3; G9, G23 |
| `goal@durable-record` | proposed from `run-relocatable` and `opens-without-env`, approved in statement 3; G10, G11, G21 |
| `goal@unattended-campaigns` | proposed from `survives-logout`, approved in statement 3 |
| `goal@complete-stop` | proposed from `survives-logout`, approved in statement 3 |
| `goal@resumable-campaigns` | proposed, approved in statement 3; G13 |
| `goal@campaign-ends-early` | the owner's statement 5, refining `campaign-time`; G14, G15, G16 |
| `goal@early-results` | the owner's statement 5; G1 |
| `goal@trust-before-time` | the owner's statement 5, generalised to the record by G2; G17, G18 |
| `goal@campaign-history` | the owner's statement 7; G19 |
| `goal@human-approval` | the owner's statement 7; G19, G20 |

## The owner's statements, verbatim

1. "Hey, this is a new project I want to start, which would consist in a vnv tool mainly aimed at
   (but not limited too) numerical simulation projects. [...] Recently, I've started building a vnv
   runner for the TrioCFD project on which I work. Because I did not find tools that would achieve
   this purpose and fulfill all of my needs. I've started to build it using a generic, reusable
   architecture. And I think it is generic enough to take it out of triocfd, into its own reusable
   project."
2. "\"generic V&V, aimed at numerical simulation but not limited to it\" was a short introduction
   sentence, something to put in a readme or other such locations as presentation. It does restate
   the goal of \"generic\" in the meaning of reusable (as a long as a project uses an architecture
   compatible with the campaign/studies/tasks shape) and that as little as possible is assumed of
   consumer projects. Aimed at numerical simulation might not need to enter goals. It can shape
   which new kinds of artifacts and comparators we develop and add over time, though. having
   artifacts and comparators working on standard numerical simulation formats such as cgns, or med
   which we use a lot around triocfd, for example, could be driven by this fact.
   project-agnostic, easy-backends, campaign-time, run-relocatable are cetainly first class goals.
   The others, I'm not yet certain how much they are. Some of those there in the list might
   actually ne specific instances/decisions derived from a more general goal."
3. "The six points you proposed as goals seem to fit and corerctly describe what I intend and aim
   for. You are right that point 5, on trust and verdicts, is a core aspect of any vnv tool. I had
   not thought from this point of view, as the intent got relocated to the back of my head under
   the more technical details of how it works in practice."
4. On `core-agnostic`: "right, I had forgotten about this. I did had in mind that the standalone
   version I would create would allow a project to declare custom artifact kinds and comparators.
   This should not be very hard to do if planned for early on."
5. On the ranking: "trust comes first. TBH, here, I see no reason campaign time would be able to
   save significant time with these kinds of skips of small tasks. The kinds of loads we are
   building for are validation campaign that take days to run in full. The costs of copying files,
   or other preparation steps, or anything related to quality, are most of the time negligible
   there. The campaign-time goal is not about making things faster, but about efficient scheduling
   of tasks/studies. It should probably not be only about full time too. When a campaign is made of
   studies with varying amounts of work, having shorter ones come out faster near the begining can
   also be quite useful, to auickly get an idea of how much is failing or not."
6. On `simple-authoring`: "simple-authoring looks more like something that a consumer of our
   project would choose to do. We are not enforcing any way in which one study or task is written
   in a consumer project."
7. "There was also another, harder and more far fetched goal I had when starting to develop
   vnv-pipeline in triocfd: ship a full server mode which would be able to manage the results of
   multiple campaign, dispaly comparison between two runs, and collect human approval, as well as
   dispaly history of exsiting studies and of their approval states. This is a far more ambitious
   piece of work afaik though."

The six points of statement 3 were, as the session proposed them: reuse across projects; anyone can
connect a project or a kind of machine, in any language; a campaign ends as early as the machine
allows; a campaign's result is a durable, self-contained record, readable when moved or archived,
with no server and no project environment; a verdict can be trusted and explained, never more
lenient than declared, saying what compared what with which comparator, version and options, and
showing what is missing; a campaign of days runs unattended, and can be stopped or resumed.

## Questions put to the owner

- G1. Within the scheduling goal, the campaign's end and the early results of short studies can
  compete. Default: the end first, early results as a tie-breaker. Answer: "G1 default is fine".
- G2. `goal@trust-before-time` extends "trust comes first" to the self-contained record. Answer: "G2
  confirmed".
- G3. One `todo` issue per goal no plan schedules. Answer: "one issue per goal, though they will not
  be achieved at once".
- G4 to G20: the round 1 findings R1 and the intent findings, each with the session's default, as
  put in the conversation: G4 R1 (default "as little as possible"), G5 H2 (drop "software"), G6 E1
  (any language), G7 E2 (a project supplies displays), G8 T1 (a declared looser comparison), G9 T2
  (the project version of each side too), G10 D1 (a web browser), G11 D2 (declared results only),
  G12 D3 (approvals in the history), G13 U1 (keep crash and reboot), G14 U3 (computing resources;
  host for reboots), G15 F1 (placement may be left to the cluster's scheduler), G16 F2 (drop the
  premise), G17 P1 (the ranking holds whatever the cost), G18 P2 (rank above early results too),
  G19 A1 (shared among the people of a project), G20 A2 (per study, per result admitted).
  Answer: "For reuse-across-projects, the sentence \"ventus serves projects other than the one it
  came from\" should not need to mention \"the project it came from\". This statement is useless
  there. For G4: as little as possible is not very actionable. Instead, I would say that what it
  assumes is \"easy to fulfill\", where easy is still a bit unclear, maybe it can be defined more
  clearly. Overall, to put it in a broad way, we aim to serve projects which are made of executable
  pieces of code, which take inputs and generate outputs, to help validating such outputs, and
  keeping track of how they changed over time. I think this is the vaguest description I can think
  of which does not make our targets broader than needed. I might be missing something it would
  rule out or reauire though. agreed on the rest of what you showed here."
- The same message describes the server architecture the owner imagines for the history, design
  to be carried into the issue of `goal@campaign-history`: "Some details about the final
  architecture shape I'd imagine to fulfill the part about keeping track of history: - there would
  be a permanent deployed server somewhere, with identity management probably. Maybe reusing an
  existing system if possible, because building that on my own seems too large of a task. - a
  validation campaign started from somewhere would not be serving its own local report. Instead, it
  would report events and advancement and artifacts of the campaign to the main server, accessible
  there as a run in progress, and this main server would be the one displaying results. - when a
  campaign is finished, it can be moved to various states, building a comparison to another older
  run can be done through the website, or various other requests. - a campaign can be declared as
  validating a specific state of the project history, and be added to a timeline of other
  campaigns. Or it can be left as a side campaign, done on a partial branch to test things in
  advance, in which case it can also be deleted. Those last 2 lines are mostly examples of what
  could be done through this server architecture, not things that are set in stone yet. The point
  is that the single server would become the main visual entry point, and that starting a campaign
  can be done at several places at once, on various machines, each run being connected and
  reporting to the same server, centralizing reporting, visualisation and archiving, plus manual
  approval from maintainers. I'm not sure how this architecture holds up overall, but it does seem
  quite strong in term of flexibility and convenience of use. afaik various other systems work the
  same way. think like conbench, argos, Visual regression tracker... I had done a bit of research a
  while back on existing similar solutions. But most of them appear to be tailored to either
  visual/images, or performance. None of them have the flexibility I want on artifact kinds afaik,
  hence why I'm starting to build my own here."
- G21. The server architecture against `goal@durable-record`; default: keep the goal, the server
  one consumer of a self-contained record. Answer: "I jsut meant that the local run would not have
  to serve itself. But it keep generating every result and reports locally (nothing gets removed if
  sent to the main server), in addition to sending artifacts to the server. And I guess we can
  still keep the feature of serving the local directory in addition to the main archive server, in
  any case. It would not cost much, and it is quite convenient."
- G22. "Easy to provide" defined as: provided by describing studies or writing an adaptation,
  without changing how the project's programs are written, built or run. Answer: "agreed".
- G23. Validation without a reference result admitted; a verdict says whether results pass their
  checks. Answer: "agreed, I had this shape in mind already: an artifact type which allows
  declaring a list of pairs criterion/boolean verdict, which validates if true, and still gets
  compared to previous runs, because a study can exist for instance to show a missing/failing
  capability which gets fixed later."
- G24 to G33: the round 2 findings, each with the session's default, as put in the conversation:
  G24 HD1/HD2 (the head bounds the reuse goal; programs run without interaction), G25 RA1 (default:
  POSIX-like hosts only, Windows out of scope), G26 SV1 (missing from the campaign fails, missing
  from the reference shown as new), G27 TV1 (the verdict names enough), G28 DR1 (logs under the
  rule of outputs), G29 CS1 (queued work withdrawn), G30 RC1 (any host the campaign uses), G31 RC2
  (a resume never silently mixes versions), G32 ER1 (state the outcome), G33 CH1 (the campaigns
  the people choose to keep). Answer: "G25: windows is not out of scope. agreed on the other
  defaults". G25's answer leaves `goal@reuse-across-projects` without a host assumption.
- G34 to G39: the round 3 findings, with the session's proposals: G34 RA2 ("Any project whose
  validation runs executable programs"), G35 RA3 ("produce their outputs by running"), G36 RC3 ("A
  resume never mixes work done on two versions of the project"), G37 RA4 (keep the absence of a
  host assumption as a direction, a platform reached through an adaptation of computing resources),
  G38 SV2 ("unless the project declared it optional"), G39 DR2 ("ventus's own logs and those the
  project declares"). Answer: "defaults on all, batch approved, stop the rounds". The repairs of
  G34 to G39 are unreviewed by a goal reviewer's round; the goals axis of the review before the
  merge reads them.

## Rounds

### Round 1

One reviewer, draft mode, over the head and eight goals. 22 findings: by rule, 2: 2, 3: 8, 4: 6,
5: 4, 6: 1, contradiction (b): 1; by route, settled 5, intent 16, contradiction 1; by grade, blocks
2 (H1, R1), asks 16, minor 4. All on new wording.

Outcomes:

- H1 (settled, blocks): repaired, a verdict is given per study, in the head and its definition.
- T3, U2, F3, A3 (settled, minor): repaired by splitting. `trustworthy-verdicts` became
  `goal@strict-verdicts` and `goal@traceable-verdicts`; `goal@unattended-campaigns` became `goal@unattended-campaigns`,
  `goal@complete-stop` and `goal@resumable-campaigns`; `efficient-scheduling` became `goal@campaign-ends-early` and
  `goal@early-results`, the latter carrying G1's answer as its qualifier; `history-and-approval` became
  `goal@campaign-history` and `goal@human-approval`.
- R1 (contradiction, blocks) and the 16 intent findings: put to the owner, G4 onwards, wording
  kept until the answers.

The reviewer's report, verbatim, follows.

# Goal review, draft mode, round 1: ventus initial goals

Tree read: docs/goals.md of the working tree (modified, uncommitted; HEAD holds only the head "No entry yet"), confirmed as the goals home by `cargo klarch anchors` ("goal  docs/goals.md"). The tree matches the brief: the head plus eight goals, all new, no existing goals. Record read whole: docs/goal-reviews/2026-11-30-initial-goals.md (Round 1: pending). Background read: vnv-pipeline docs/design.md §12, docs/specs/task-graph-core.md §2.1. No goal cites anything (rule 8 holds throughout); every goal sits in the root's home.

Statements of the owner are cited as S1 to S7, by their number in the record.

#### Head of the home

H1. Rule 3, `blocks`, `settled`. "verdict" has two units. Head: "gives a verdict on each result". Definition paragraph: "A **verdict** says whether a study's results agree with the reference." So one says a verdict per result, the other a verdict per study. Repair: give "verdict" one unit in the head and in its definition. If the drafter cannot tell which unit the owner means, put the choice to the owner. The vnv-pipeline background compares per artifact and gives a verdict per study.

H2. Rule 4, `asks`, `intent`. Head: "a verification and validation tool for software projects". S1: "a vnv tool mainly aimed at (but not limited too) numerical simulation projects". S2: "as long as a project uses an architecture compatible with the campaign/studies/tasks shape". The owner never says "software". Case where the readings differ: a project with no software of its own, such as a test bench or a set of measured data whose validation has the campaign/study/task shape. `goal@reuse-across-projects` admits it ("Any project whose validation is made of campaigns, studies and tasks"), but the head's "software projects" can be read to exclude it.

Boundary block material:
- Asks of future work: a tool that runs a project's validation work, compares its output with a reference and gives verdicts.
- Requires: every result of a study is compared with the matching result of a reference ("A study produces results, each compared with the matching result of a reference").
- Admits: a reference that is an earlier campaign, an analytic solution or measured data ("such as an earlier campaign").
- Rules out: a study whose results ventus never compares, if read strictly.
- Cases the owner may not intend: the non-software project of H2. A study whose pass or fail is decided inside the study itself, with no reference result. Only admitted, for information.
- Siblings: it defines the shared words of every goal. It touches `goal@reuse-across-projects` (H2) and `trustworthy-verdicts` (H1: unit of a verdict).

#### `goal@reuse-across-projects`

R1. Contradiction (b), `blocks`, `contradiction`. The owner's statement: S2, "that as little as possible is assumed of consumer projects". The draft: "which assumes nothing else of it" and "ventus assumes nothing else of it: no language, build system, file layout, environment or vocabulary". The draft drops the hedge "as little as possible" without showing it to the owner (the record lists the source as "the owner's statement, refining `project-agnostic`" and does not flag the change). The two wordings point the work in different directions on these cases:
- tasks run as operating-system processes that ventus launches (the background spec's `#process-backends`);
- results are files;
- a POSIX-like host.
"As little as possible" allows such an assumption where it is needed. "Nothing else" rules each one out unless the project declares it.

Boundary block material:
- Asks of future work: ventus serves projects other than TrioCFD, and anything it needs to know about a project comes from that project.
- Requires: a project with its own language, build system, file layout and environment can use ventus once it describes its studies. No TrioCFD vocabulary in ventus.
- Admits: any way a project chooses to write its studies and tasks (S6: "We are not enforcing any way in which one study or task is written").
- Rules out: any assumption about a project beyond the campaign/study/task shape and what the project declares. This includes R1's cases.
- Cases the owner may not intend: R1's three cases.
- Siblings: `goal@easy-adaptation`, which shares the aspect "how its studies are found, prepared and run, and what they produce". They can both be met. Head: H2.

#### `goal@easy-adaptation`

E1. Rule 3, `asks`, `intent`. Title: "in the language of their choice". Body: "can be written in a language other than the one ventus is written in". The title means any language. The body only needs at least one language that is not ventus's. Case where the readings differ: a design that takes adaptations only as Python plugins. It meets the body but not the title. Source of the intent: `easy-backends`, "anyone can write a project or executor backend, in any language", which S2 calls "certainly first class".

E2. Rule 4, `asks`, `intent`. The draft: "a kind of result: how it is compared with its reference and shown". S4 covers kinds and comparators only: "allow a project to declare custom artifact kinds and comparators". The owner never says "shown". Case: a project that declares a field kind in CGNS or MED (formats the owner names in S2). The goal then requires that the project can supply how this kind is displayed, without any change to ventus. The vnv-pipeline background (`core-agnostic`) kept viewers inside the tool.

Boundary block material:
- Asks of future work: adapting ventus to a project, to an execution resource and to a result kind, with no change to ventus, in another language.
- Requires: a project can declare its own result kinds and comparisons (S4). It can run the tasks anywhere from one workstation to a cluster that has its own scheduler. It can display a custom kind (E2).
- Admits: ventus shipping its own adaptations, such as a local executor or standard kinds.
- Rules out: an adaptation that needs a change to ventus, or that can only be written in ventus's language.
- Cases the owner may not intend: E1's Python-only plugins. E2's custom viewer.
- Siblings: `goal@reuse-across-projects`, which shares an aspect. `trustworthy-verdicts`: T1 below. `efficient-scheduling`: F1 below (a cluster with a scheduler of its own). `goal@durable-record`: a custom display has to work with no project environment ("It opens ... without the project's environment"). They can both be met if the display is produced at run time.

#### trustworthy-verdicts

T1. Rule 3, `asks`, `intent`. The goal says: "A verdict is never more lenient than the project declared: a result agrees with its reference only when they are identical, unless a tolerance was declared for that result." `goal@easy-adaptation` says: "a project can declare kinds of results and comparisons of its own". Readings: (i) "identical" means identical under the declared comparison, so a project's comparison is itself the declaration; (ii) "identical" means identical content, and the only leniency allowed is a declared tolerance. Case: a project comparison that ignores a timestamp header in an output file, or one that judges agreement with a statistical test. Reading (i) allows it. Reading (ii) does not, unless that comparison counts as a "tolerance".

T2. Rule 3, `asks`, `intent`. "Every verdict says what was compared with what, by which comparison, at which version and with which options". The text does not say whose version: the comparison's, the project's that produced the results, or ventus's. The source `comparison-traceable` says "names the comparator, its version and its options". Case: a verdict that records the comparator's version but not the project commit the results came from. Reading "comparison's version", it meets the goal. Reading "the project's version", it fails "so that it can be reproduced".

T3. Rule 5, `minor`, `settled`. Two intents. One is "never more lenient than the project declared" (with "a result missing on either side is shown"). The other is "Every verdict says what was compared with what ... so that it can be reproduced". Each means something without the other. The title shows the split: "can be trusted and explained". Repair: split into two goals. Note that S3 approved them as one point ("point 5, on trust and verdicts").

Boundary block material:
- Asks of future work: comparisons that are exact unless a tolerance is declared, verdicts that state where they came from, and a missing result shown on either side.
- Requires: no passing on a missing result. No implicit tolerance. Each verdict carries what was compared, the comparison, its version and its options.
- Admits: any number of declared tolerances. Results marked as context, if the project declares it.
- Rules out: a default comparison that is looser than identity. A verdict with no account of how it was reached.
- Cases the owner may not intend: T1's header-ignoring comparison, under reading (ii).
- Siblings: `goal@easy-adaptation` (T1). `goal@trust-before-time`, which ranks this goal above the campaign's time. `history-and-approval`: a person's approval of a result that differs from its reference. If the approval changed the verdict, the verdict would be more lenient than declared. The two goals can both be met if approval is kept apart from the verdict. Listed for information.

#### `goal@durable-record`

D1. Rule 3, `asks`, `intent`. "stays complete and readable ... It opens with no server running and without the project's environment." The text does not say what "opens" needs. Readings: (i) it needs ventus installed but nothing else; (ii) it needs only standard tools, such as a web browser. Case: a record that only a `ventus` command can display. Under (i) it meets the goal, under (ii) it fails it. The source `opens-without-env` says "a saved campaign opens without a server and without the project environment" and does not settle this either.

D2. Rule 4, `asks`, `intent`. "The record of a campaign, its results, verdicts, logs and report, stays complete". S3 approved "a campaign's result is a durable, self-contained record". It does not say whether every raw output goes into the record. Case: a CFD campaign whose results include fields of many gigabytes. The goal requires the record to hold them whole. It rules out a record that keeps only a reference to large outputs left in place.

D3. Rule 3, `asks`, `intent`. The word "complete" against `history-and-approval`, which "collects a person's approval of a result, and shows ... their approval states over time". Readings: the approvals of a campaign's results are part of its record, or they live in the history, outside the record. Case: an archived record moved to another site. Under the first reading it carries its approvals. Under the second it carries none, and it is still "complete".

Boundary block material:
- Asks of future work: a record that can be moved, copied and archived, and read with no server and no project environment.
- Requires: no path in the record that depends on where the record is (source `run-relocatable`, S2 "certainly first class"). Results, verdicts, logs and report are inside the record.
- Admits: any format or layout of the record. A server that is used while the campaign runs.
- Rules out: a record that needs a running server or the project's environment to open. A record whose content lives outside it.
- Cases the owner may not intend: D2 (large outputs). D1 (ventus needed to open the record).
- Siblings: `goal@trust-before-time` ranks this goal above the campaign's time. `history-and-approval` (D3). `goal@easy-adaptation` (custom displays with no project environment).

#### `goal@unattended-campaigns`

U1. Rule 4, `asks`, `intent`. The draft: "Work interrupted, by a stop, a crash of ventus or a reboot of the machine, can be resumed without running again what had finished." S3 approved "a campaign of days runs unattended, and can be stopped or resumed". The source `survives-logout` covers logout and a stop that reaches every task. The owner's words do not cover the crash and reboot causes. Case: the host reboots in the middle of a campaign on a workstation. The goal requires that every task finished before the reboot is kept and not run again.

U2. Rule 5, `minor`, `settled`. Three intents, each meaningful without the others:
- runs to its end with no session open;
- "can be stopped at any time, all of its work stopping with it";
- resumes without running again what had finished.
Repair: split them. The owner approved them as one point in S3.

U3. Rule 3, `asks`, `intent`. "machine" has no defined meaning across the set:
- `goal@unattended-campaigns`: "a reboot of the machine";
- `efficient-scheduling`: "as early as the machine it runs on allows";
- `goal@easy-adaptation`: "the machines that run the tasks, from one workstation to a cluster".
Case: a campaign that a login node drives on a cluster. "Reboot of the machine" can mean the login node or a compute node running tasks. "The machine it runs on" can mean the login node or the whole cluster allocation.

Boundary block material:
- Asks of future work: detached execution, a stop that reaches every task, and resumption that keeps finished work.
- Requires: the campaign goes on after logout. A stop reaches tasks that run on remote executors. Finished work survives a crash or a reboot.
- Admits: resumption that the user starts by hand. Rerunning a task that was interrupted halfway.
- Rules out: a campaign tied to the user's session. A stop that leaves tasks running. A resume that runs finished work again.
- Cases the owner may not intend: U1 (reboot).
- Siblings: `goal@easy-adaptation` (stopping work on a cluster that has a scheduler of its own). `trustworthy-verdicts`: a resumed campaign whose project changed between stop and resume gives results from two versions, which touches "at which version". They can both be met.

#### efficient-scheduling

Known open question (end of campaign against early short results): I read it the same way as the brief. The two compete, and no ranking states which comes first.

F1. Rule 3, `asks`, `intent`. Title: "ventus schedules a campaign's work". Body: "The goal is the order and the placement of the work". `goal@easy-adaptation` says: "a cluster with a scheduler of its own". Readings: (i) ventus decides order and placement itself, even on such a cluster; (ii) ventus may hand placement to the cluster's scheduler. Case: a campaign on a Slurm cluster. Under (i), letting Slurm place the jobs fails the goal. Under (ii), it meets it. The background spec holds this as an open thread (`policy-placement`).

F2. Rule 2, `asks`, `intent`. "copying, preparing and checking cost little next to campaigns that run for days" is a premise that argues the scope. It is not an outcome. The owner's words in S5 were "are most of the time negligible", and the draft drops "most of the time". Under the goal standard, an argument for a design goes in a design head that cites the goal. Question for the owner: does the sentence state an intent (step speed is out of this goal's scope), or only a reason? If it is a reason, it leaves the goal.

F3. Rule 5, `minor`, `settled`. Two intents: "A campaign ends as early as the machine it runs on allows" and "the results of short studies come out early in the campaign". Each means something without the other, and they compete (the known question). Repair: split into two goals. The ranking between them is then a goal of its own or a qualifier, whichever the owner rules.

Boundary block material:
- Asks of future work: a scheduling policy for order and placement that brings the campaign's end and short studies' results forward.
- Requires: no idle capacity while ready work waits. Short studies early.
- Admits: any policy, such as bottom-level priority. Speeding up individual steps.
- Rules out: an order that delays the end, or short results, when the machine could avoid it.
- Cases the owner may not intend: F1 under reading (i).
- Siblings: `goal@trust-before-time` ranks trust and the record above "ending a campaign earlier". It does not rank them above early short results (P2). `goal@easy-adaptation` (F1). `goal@unattended-campaigns` and `efficient-scheduling` can both be met.

#### `goal@trust-before-time`

P1. Rule 4, `asks`, `intent`. The draft: "Where ending a campaign earlier would make a verdict less trustworthy, or a campaign's record less complete or less self-contained, the verdict and the record come first." S5: "trust comes first. TBH, here, I see no reason campaign time would be able to save significant time with these kinds of skips of small tasks. ... The costs of copying files, or other preparation steps, or anything related to quality, are most of the time negligible there." The draft goes beyond the owner's words in two ways. It extends trust to the record (the record notes "generalised to the record"). It holds the ranking where the cost is large, while the owner's premise was a negligible cost (`primer@owner-word-premise`). Case: copying gigabytes of outputs into the record (D2) adds hours to a campaign. The ranking requires the copy.

P2. Rule 6, `asks`, `intent`. The ranking covers only "ending a campaign earlier". `efficient-scheduling` also asks that "the results of short studies come out early". Trust and early results can compete, and no ranking states which comes first. Case: showing a short study's verdict before its reference has been copied into the record, or before all its comparisons have run, so that it comes out early.

Boundary block material:
- Asks of future work: every trade between time and trust or the record is settled for trust and the record.
- Requires: no skipped comparison, no shortened record, to save time.
- Admits: any saving of time that costs no trust and no record content.
- Rules out: P1's case of leaving outputs out of the record to save time.
- Cases the owner may not intend: P1.
- Siblings: it ranks `trustworthy-verdicts` and `goal@durable-record` above the end-of-campaign part of `efficient-scheduling` (P2).

#### history-and-approval

A1. Rule 2, `asks`, `intent`. S7: "ship a full server mode which would be able to manage the results of multiple campaign, dispaly comparison between two runs, and collect human approval". The draft drops "server mode". If "server" names only a mechanism, rule 2 is right to drop it. If it carries an outcome, such as several people reading and approving the results from the network, the draft drops that outcome. Case: history and approvals kept in one user's local files. This meets the draft but not a shared, networked use.

A2. Rule 4, `asks`, `intent`. The draft: "collects a person's approval of a result ... their approval states over time" (approval per result). S7: "display history of exsiting studies and of their approval states" (approval states of studies). Case: a study with five results that a person approves as a whole, for example to accept a new reference. The draft requires approval per result.

A3. Rule 5, `minor`, `settled`. Two intents. One keeps and compares the history of campaigns: "keeps the results of a project's campaigns, compares any two of them, ... shows the history of each study". The other collects human approval: "collects a person's approval of a result". Each means something without the other, and the title joins them with "and". Repair: split them, unless the owner rules that they are one purpose.

Boundary block material:
- Asks of future work: storage across campaigns, comparison of any two campaigns, collection of approvals, a history view for each study. S7 calls this "a far more ambitious piece of work". The goal states a direction, not a time.
- Requires: results of past campaigns are kept. Any pair can be compared. Approval states are kept over time.
- Admits: a server, or a local store.
- Rules out: nothing beyond failing what it requires.
- Cases the owner may not intend: A1 (local-only). A2 (approval per result).
- Siblings: `goal@durable-record` (D3: where approvals live, and "opens with no server running"). `trustworthy-verdicts`: approval kept apart from the verdict, listed for information.

#### Met outside the task

None.

#### Decided

None.

#### Counts

22 findings.

By rule:

| rule | findings |
| --- | --- |
| 2 | 2 |
| 3 | 8 |
| 4 | 6 |
| 5 | 4 |
| 6 | 1 |
| (b) | 1 |

By route:

| route | findings |
| --- | --- |
| settled | 5 |
| intent | 16 |
| contradiction | 1 |

By grade:

| grade | findings |
| --- | --- |
| blocks | 2 (H1, R1) |
| asks | 16 |
| minor | 4 |

### Round 2

One reviewer, draft mode, over the head and thirteen goals, all wording new since round 1 or
reworded by the owner's answers. 11 findings: by rule, 2: 1, 3: 6, 4: 3, 6: 1; all intent, all
asks; none blocks. The stop rule of the goal-setting skill holds: no blocks finding on old wording
in round 2. The findings go to the owner beside the goals, unrepaired, as G24 onwards. The
reviewer's "Met outside the task" items, a stale sources table and the owner's server statement
missing from this record, are repaired above.

The reviewer's report, verbatim, with the boundary block of the head and of each goal, follows.

#### Goal review, draft mode, round 2: ventus initial goals

Tree read: docs/goals.md of the working tree, confirmed as the goals home by `cargo klarch anchors` ("goal  docs/goals.md"). HEAD holds only the head "No entry yet". The working tree holds the head and 13 level-two headings (`grep -c '^## '` gives 13), all new, which matches the brief. No goal and no part of the head cites anything (grep for backticks other than slugs finds none), so rule 8 holds throughout. Every goal sits in the root's home. Record read whole: docs/goal-reviews/2026-11-30-initial-goals.md (statements S1 to S7, answers G1 to G23, round 1). Background read for sources only: vnv-pipeline docs/design.md §12 and docs/specs/task-graph-core.md §2.1.

I report no question the record holds as answered unless the current text reads differently from the answer. The checks against answered questions: T1/G8 (declared looser comparison), T2/G9, D1/G10, D2/G11, D3/G12, U1/G13, U3/G14, F1/G15, F2/G16, P1/G17, P2/G18, A1/G19, A2/G20, E1/G6, E2/G7, H2/G5, R1/G4 and G22, G23, G1, G2, G21. The current text carries each of these answers. The findings below are on wording that is new in this round, or on cases these answers did not reach.

#### Head of the home

HD1. Rule 3, `asks`, `intent`. The head says: "ventus serves projects made of executable programs that take inputs and produce outputs". The title of `goal@reuse-across-projects` says: "Any project whose validation is made of campaigns, studies and tasks can use ventus". The head's sentence comes from the owner's G4 answer, given about `goal@reuse-across-projects`: "For reuse-across-projects, [...] Overall, to put it in a broad way, we aim to serve projects which are made of executable pieces of code, which take inputs and generate outputs, [...] which does not make our targets broader than needed." Reading (i): the head bounds `goal@reuse-across-projects`, so "any project" means any project made of executable programs. Reading (ii): `goal@reuse-across-projects` stands on the campaign/study/task shape alone (S2: "as long as a project uses an architecture compatible with the campaign/studies/tasks shape"). Case where the two readings differ: a project whose validated outputs come from a test bench or from measured data, not from programs of its own, and whose validation is organised as campaigns, studies and tasks. Under (ii), ventus must serve it. Under (i), it is out of scope. If the owner means (i), rule 5 puts the qualifier in the goal it bounds. Which reading holds is the owner's call.

HD2. Rule 4, `asks`, `intent`. The owner gave the head's sentence with a doubt: "I might be missing something it would rule out or reauire though." The statements do not cover what "made of executable programs that take inputs and produce outputs" rules out. These are the cases for the owner to rule on:
- a library with no executable of its own, validated through driver programs the project writes for its studies;
- a project whose outputs come only through an interactive or graphical program;
- a project of notebooks or scripts run inside an interpreter session;
- the test bench or measured-data project of HD1.
What the head requires is also new: "keep track of how they change over time". This makes history a purpose of the whole project, beside `goal@campaign-history`.

Boundary block material:
- Asks of future work: a tool that runs a project's validation work, checks each result against a reference or a declared criterion, gives a verdict per study, and tracks how outputs change over time.
- Requires: every result is checked ("Each result is checked: compared with the matching result of a reference [...] or judged by a criterion the project declares"). A verdict is given per study ("A study's verdict says whether its results pass their checks").
- Admits: a reference that is an earlier campaign, an analytic solution or measured data. A result that is both judged by a criterion and compared with a previous campaign: G23's shape ("still gets compared to previous runs") is admitted by "or", not required. Results the project declares as context only, which never fail a verdict (vnv-pipeline `role-explicit`), are admitted through `goal@strict-verdicts`' "unless the project declared a looser comparison".
- Rules out (under reading (i) of HD1): projects that are not made of executable programs.
- Cases the owner may not intend: HD1, HD2.
- Siblings: it defines the shared words of every goal. `goal@reuse-across-projects` (HD1). `goal@campaign-history` restates the "keep track over time" purpose for the history across campaigns. The two can both be met.

#### `goal@reuse-across-projects`

RA1. Rule 4, `asks`, `intent`. The goal says: "ventus assumes no language, build system, file layout, environment or vocabulary of the project" and "the project provides it by describing its studies or by writing an adaptation, without changing how its programs are written, built or run." G22 agreed the second sentence. The owner's statements (S2 "as little as possible is assumed", G4 "easy to fulfill", G22) do not cover the platform its programs run on. Case: a project whose programs run only on Windows, or only on a platform other than the hosts ventus supports. Both sentences require ventus to run that project's tasks on that platform, since anything less changes "how its programs are [...] run". This rules out a ventus that supports only POSIX hosts. Round 1's R1 listed "a POSIX-like host" as a case under the old wording. The current wording reaches it again through G22's clause.

Boundary block material:
- Asks of future work: a ventus usable by any project of the campaign/study/task shape. What it needs from a project comes from a description or an adaptation.
- Requires: no assumption of the project's language, build system, file layout, environment or vocabulary. No change to the project's programs, their build or the way they run.
- Admits: any form of description, and any way a project writes its studies (S6). An adaptation of any size: "easy" is defined by the means (G22), not by effort.
- Rules out: a ventus that needs the project to restructure its programs, its build or how they run. A ventus that carries a project's vocabulary.
- Cases the owner may not intend: RA1 (a platform ventus does not support).
- Siblings: `goal@easy-adaptation`, which shares the aspect "how its studies are found, prepared and run, and what they produce". It also gives "adaptation" its members, and both goals can be met. Head (HD1).

#### `goal@easy-adaptation`

Conforming. Within the batch's text I find no finding beyond those the record answered (E1/G6, E2/G7).

Boundary block material:
- Asks of future work: adaptation of ventus to a project, to computing resources and to a kind of result, with no change to ventus, written in any programming language.
- Requires: a project can declare its own kinds of results, comparisons and displays. Computing resources can range from one workstation to a cluster with its own scheduler. An adaptation needs no change to ventus and can be written in any language.
- Admits: adaptations that ventus ships itself. Any protocol between ventus and an adaptation. A criterion-judged result whose criterion the project computes inside a declared kind (G23's shape).
- Rules out: an adaptation that needs a change to ventus, or that can only be written in some languages.
- Cases the owner may not intend: none found.
- Siblings: `goal@reuse-across-projects` (shared aspect). `goal@durable-record`: a project's own display has to open "in a web browser, with no server running and without the project's environment". Both can be met when the display is produced into the record at campaign time. A display that needs the project's software at reading time is ruled out. `goal@complete-stop`: each computing-resources adaptation has to let a stop reach its tasks. Both can be met. `goal@campaign-ends-early`: placement left to the resources' own scheduler is admitted.

#### `goal@strict-verdicts`

SV1. Rule 3, `asks`, `intent`. "A result missing on either side is shown, never passed over." The title says: "A verdict is never more lenient than the project declared". The head says: "A study's verdict says whether its results pass their checks." Reading (i): a missing result is shown in the report, and the study's verdict is not affected by it. Reading (ii): a result with a missing side cannot pass its check, so the study's verdict fails. Case where the two readings differ: a result the campaign produces and the reference lacks, such as a result newly added to a study. Under (i) the study can pass and the missing reference is shown. Under (ii) every study whose set of results grows fails until a new reference exists. The source `presence-visible` ("shown, per artifact") supports (i). The title supports (ii).

Boundary block material:
- Asks of future work: checks that are never looser than declared, identity as the default comparison, and missing results always shown.
- Requires: identity unless a looser comparison is declared for the result. A missing side is shown.
- Admits: any number of declared looser comparisons, a project's own comparison counting as a declaration (G8). Results declared as context.
- Rules out: a default comparison looser than identity. A missing result that goes unreported. A verdict made more lenient by anything the project did not declare, a person's approval included.
- Cases the owner may not intend: SV1 (a new result with no reference).
- Siblings: `goal@traceable-verdicts` (shared object, no conflict). `goal@trust-before-time` ranks it above time. `goal@human-approval`: an approval that turned a failing verdict into a pass would be more lenient than declared. `goal@human-approval` does not require that, so the exclusion holds. For information.

#### `goal@traceable-verdicts`

TV1. Rule 3, `asks`, `intent`. "[...] and the comparison or criterion used, at which version and with which options, so that it can be reproduced." Reading (i): the verdict names enough to reproduce the check. Reading (ii): the check must stay reproducible, so every version of a comparison stays runnable, and both sides of the check stay reachable. Case where the two readings differ: a record moved alone to another site a year later. The comparison it used has moved from version 1 to version 3, and its reference side is an earlier campaign whose record is not there. Under (i) the verdict meets the goal by naming "version 1" and the reference campaign. Under (ii) the project must keep version 1 runnable and the reference side reachable. `goal@durable-record` keeps only the campaign's own record self-contained.

Boundary block material:
- Asks of future work: every verdict states, per result, what was compared with what, the project version of each side, and the comparison or criterion with its version and options.
- Requires: those facts are on every verdict.
- Admits: recording more, such as the version of ventus.
- Rules out: a verdict with no account of how it was reached.
- Cases the owner may not intend: TV1 under reading (ii).
- Siblings: `goal@strict-verdicts`. `goal@durable-record` (TV1: the reference side outside the record). `goal@resumable-campaigns`: a resumed campaign can hold results of two project versions, and per-result versions meet this goal. `goal@trust-before-time`.

#### `goal@durable-record`

DR1. Rule 3, `asks`, `intent`. "The record of a campaign, its declared results, verdicts, logs and report, stays complete [...]. Outputs a project does not declare as results may stay outside the record." A task's log is also an output of the program. Case: a solver whose standard output, which the project does not declare as a result, is several gigabytes. Reading (i): it is a log, and the record has to hold it whole. Reading (ii): it is an undeclared output, and it may stay outside the record. G11 ("declared results only") answered for outputs and did not settle logs.

Boundary block material:
- Asks of future work: a record that can be moved, copied and archived, and whose report opens in a web browser with no server and no project environment.
- Requires: declared results, verdicts, logs and report are inside the record. The report opens in a browser without a server and without the project's environment.
- Admits: a server that serves the record, local or central, in addition (G21). Copies sent to a central server, with the local record kept whole (G21: "nothing gets removed if sent to the main server").
- Rules out: a record whose report needs a running server, ventus itself (G10) or the project's environment. A record whose declared results live outside it.
- Cases the owner may not intend: DR1 (large undeclared logs).
- Siblings: `goal@trust-before-time` ranks it above time. `goal@human-approval` keeps approvals apart from the record (G12), and both can be met. `goal@easy-adaptation` (displays). `goal@traceable-verdicts` (TV1). `goal@campaign-history`: a consumer of records, and both can be met.

#### `goal@unattended-campaigns`

Conforming.

Boundary block material:
- Asks of future work: a campaign detached from the user's session.
- Requires: a campaign of days runs to its end after the user's session closes.
- Admits: the same for short campaigns. Any detaching mechanism.
- Rules out: a campaign tied to the session that launched it.
- Cases the owner may not intend: none found.
- Siblings: `goal@complete-stop` and `goal@resumable-campaigns` (the owner's one point in S3, split). They can all be met.

#### `goal@complete-stop`

CS1. Rule 3, `asks`, `intent`. The title says: "A campaign can be stopped at any time, all of its work stopping with it". The body says: "A stop reaches every task the campaign started, wherever it runs." Case: on a cluster whose scheduler the computing resources come with (`goal@campaign-ends-early`: "Placement may be left to a scheduler the computing resources come with"), a task submitted by the campaign is still waiting in the scheduler's queue at the stop. Reading the body, a task waiting in the queue was not "started", and the stop need not reach it, so it can start later. Reading the title, it is the campaign's work and has to be stopped.

Boundary block material:
- Asks of future work: a stop that reaches every task, on every computing resource.
- Requires: no task keeps running after a stop, wherever it runs.
- Admits: a stop that keeps finished work for a resume.
- Rules out: a stop that leaves tasks running on remote resources.
- Cases the owner may not intend: CS1.
- Siblings: `goal@resumable-campaigns` (a stop is one cause of interruption). `goal@easy-adaptation` (each resources adaptation has to support the stop). `goal@unattended-campaigns`.

#### `goal@resumable-campaigns`

RC1. Rule 3, `asks`, `intent`. "Work interrupted, by a stop, a crash of ventus or a reboot of a host it runs on, can be resumed". The word "it" can mean ventus, which is the nearest noun, or the campaign. G14 answered "host for reboots", but not whose host. Case: a cluster compute node that reboots after some tasks have finished there and left their outputs on the node's local disk, while ventus runs on a login node. If "it" is ventus, the goal does not cover this reboot. If "it" is the campaign, the finished outputs have to survive the node's reboot.

RC2. Rule 6, `asks`, `intent`. The goal says: "what had finished before the interruption is kept, not run again". `goal@trust-before-time` says: "Where ending a campaign earlier [...] would make a verdict less trustworthy [...], the verdict and the record come first, whatever the time saved." Under one condition, these two compete: the project changes between the interruption and the resume. Case: the user fixes a bug after a stop and resumes. A study then holds tasks finished at the old version and tasks run at the new one. If such a verdict is less trustworthy, `goal@trust-before-time` asks for the finished tasks to run again. `goal@resumable-campaigns` rules that out. It is the owner's call whether the ranking reaches resumption, or whether the purpose of resuming is something other than time.

Boundary block material:
- Asks of future work: resumption after a stop, a crash or a reboot, keeping finished work.
- Requires: finished work survives the three causes and is not run again.
- Admits: running again work that was interrupted halfway. A resume the user starts by hand. Other causes of interruption.
- Rules out: a resume that runs finished work again.
- Cases the owner may not intend: RC1 (a compute node's reboot), RC2 (a project changed between stop and resume).
- Siblings: `goal@trust-before-time` (RC2). `goal@traceable-verdicts` (per-result project versions). `goal@complete-stop`.

#### `goal@campaign-ends-early`

Conforming. The questions of how much and by what means it leaves open are breadth, and F1/G15 and F2/G16 are answered.

Boundary block material:
- Asks of future work: the order and placement of a campaign's work that bring its end forward on the resources it is given.
- Requires: no avoidable delay of the end from order or placement.
- Admits: any scheduling policy. Placement left to the resources' own scheduler. Work on the speed of steps, which this goal neither asks for nor forbids.
- Rules out: an order or a placement that delays the end when the resources would allow an earlier one.
- Cases the owner may not intend: none found.
- Siblings: `goal@early-results`, which gives way to this goal by its own qualifier. `goal@trust-before-time` ranks trust and the record above it. `goal@easy-adaptation`.

#### `goal@early-results`

ER1. Rule 2, `asks`, `intent`. The goal says: "The results of short studies come out early in a campaign [...]. A user sees soon how much of a campaign is failing." The second sentence states an outcome, and the first can be read as one mechanism for it. S5 says: "having shorter ones come out faster near the begining can also be quite useful, to auickly get an idea of how much is failing or not." Case where the two differ: a campaign whose short studies are smoke tests that nearly always pass, while a sample of long studies would show the share of failures sooner. Read with "short studies" as the outcome, the campaign brings the short ones forward. Read with "how much is failing" as the outcome, it brings the sample forward. The owner's words name the short studies, but they give the failing share as the reason.

Boundary block material:
- Asks of future work: an order that brings short studies' results early, while the campaign's end comes first.
- Requires: short studies early, wherever that does not delay the end.
- Admits: any way of showing results while the campaign runs.
- Rules out: bringing short studies forward at the cost of the campaign's end.
- Cases the owner may not intend: ER1.
- Siblings: `goal@campaign-ends-early` (ranked above it by its own qualifier, G1). `goal@trust-before-time` (ranked above it, G18).

#### `goal@trust-before-time`

Conforming. For the relation to `goal@resumable-campaigns`, see RC2.

Boundary block material:
- Asks of future work: every trade between the time a campaign takes, or the order its results come out in, and the verdict's trust or the record's completeness, settles for trust and the record.
- Requires: no comparison skipped, no record shortened and no record left less self-contained, to save time or to bring results out sooner, whatever the time saved (G17).
- Admits: any saving of time that costs neither.
- Rules out: leaving declared results out of the record to end sooner. Showing a verdict early that a later check could change, if that makes it less trustworthy.
- Cases the owner may not intend: RC2 (resumption across a project change).
- Siblings: it ranks `goal@strict-verdicts`, `goal@traceable-verdicts` and `goal@durable-record` above `goal@campaign-ends-early` and `goal@early-results`. It may reach `goal@resumable-campaigns` (RC2).

#### `goal@campaign-history`

CH1. Rule 4, `asks`, `intent`. The goal says: "ventus keeps the results of a project's campaigns". S7 says: "manage the results of multiple campaign". The draft reads as every campaign of the project, with its results whole and no bound in time. The owner's statements do not cover these cases:
- a developer's local campaign of a few studies, run to debug;
- results of many gigabytes per campaign, such as CFD fields, kept for every campaign.
G21's "nothing gets removed if sent to the main server" is about the local record, not about what the history keeps. The owner's message on the server architecture is not in the record verbatim (see "Met outside the task"), so this goal could not be checked against it.

Boundary block material:
- Asks of future work: a store across campaigns, comparison of any two campaigns, and a history of each study's results shown to the people of the project.
- Requires: results of a project's campaigns are kept. Any two campaigns can be compared. Each study's history is shown to the people working on the project (G19: shared among them).
- Admits: a central server fed by campaigns, with local records kept and still servable (the owner's architecture, design, per the brief and G21). Any store.
- Rules out: nothing beyond failing what it requires.
- Cases the owner may not intend: CH1.
- Siblings: `goal@durable-record` (records are its input, and both can be met). `goal@human-approval` (approval states shown over time, G12). The head ("keep track of how they change over time").

#### `goal@human-approval`

Conforming.

Boundary block material:
- Asks of future work: people approve a study's results, as a whole or per result, and the approval states are kept and shown over time.
- Requires: approval per study and per result (G20). Approval states kept apart from the campaigns' records (G12) and shown over time.
- Admits: any rights model among the people of the project. An approval used to accept a new reference.
- Rules out: approvals stored inside a campaign's record as its only home.
- Cases the owner may not intend: none found.
- Siblings: `goal@campaign-history` (shown together over time). `goal@strict-verdicts`: an approval that changed a verdict to a pass is ruled out there, and this goal does not require it, for information. `goal@durable-record` (kept apart, G12).

#### Met outside the task

1. The brief says the record holds "every statement of the owner verbatim". It does not hold the owner's message on the server architecture. The record says at lines 95-96 that it is "kept in the conversation, and to be carried into the issue of `goal@campaign-history`". Only G21's answer is quoted. So `goal@campaign-history` and `goal@durable-record` were checked against G21 and S7 alone.
2. The record's "Sources of each goal" table (lines 8-18) is stale against the tree. It still lists the slugs from before the split: trustworthy-verdicts, efficient-scheduling and history-and-approval. It has no row for `goal@complete-stop`, `goal@resumable-campaigns`, `goal@strict-verdicts`, `goal@traceable-verdicts`, `goal@campaign-ends-early`, `goal@early-results`, `goal@campaign-history` or `goal@human-approval`, which are traced only through the round 1 outcomes. The head's row ("proposed from the owner's first message and from the survey") does not name the G4 answer that its first sentence now comes from. The `goal@reuse-across-projects` row does not name G4 and G22.

#### Decided

None.

#### Counts

11 findings.

By rule:

| rule | findings |
| --- | --- |
| 2 | 1 (ER1) |
| 3 | 6 (HD1, SV1, TV1, DR1, CS1, RC1) |
| 4 | 3 (HD2, RA1, CH1) |
| 6 | 1 (RC2) |

By route:

| route | findings |
| --- | --- |
| settled | 0 |
| intent | 11 |
| contradiction | 0 |

By grade:

| grade | findings |
| --- | --- |
| blocks | 0 |
| asks | 11 |
| minor | 0 |

Conforming: `goal@easy-adaptation`, `goal@unattended-campaigns`, `goal@campaign-ends-early`, `goal@trust-before-time`, `goal@human-approval`.

### Round 3

One reviewer, draft mode, over the head and thirteen goals, eight reworded by G24 to G33. 6
findings: by rule, 3: 4, 4: 2; all intent, all asks; none blocks; one (RA4) on old wording. The stop
rule holds: no blocks finding on old wording. The findings go to the owner beside the goals,
unrepaired, as G34 onwards, with the session's proposed wording where the conversation's full
defaults already answer them.

The reviewer's report, verbatim, follows.

#### Goal review, draft mode, round 3: ventus initial goals

#### What I read

- The goals home is docs/goals.md: `cargo klarch anchors` prints "goal  docs/goals.md". HEAD holds only the head "No entry yet". The working tree holds the head and 13 level-two headings (`grep -c '^## '` gives 13). This matches the brief.
- No goal and no part of the head cites anything. A grep for backticks other than the slug spans finds none in docs/goals.md, so rule 8 holds throughout. Every goal sits in the root's home.
- I read the record docs/goal-reviews/2026-11-30-initial-goals.md whole: S1 to S7, G1 to G33, and rounds 1 and 2.
- **How I split old wording from new.** I diffed the working tree against the snapshot `scratchpad/goals-round2.md` (23:38, five minutes before round 2's report). I checked that round 2's quotations match the snapshot: "A stop reaches every task the campaign started, wherever it runs.", "a reboot of a host it runs on", "Outputs a project does not declare as results may stay outside the record." and "A result missing on either side is shown, never passed over." all do.
- The diff confirms the brief. These parts changed: the title of `goal@reuse-across-projects` (it adds "of executable programs") and its new first body sentence; the bodies of `goal@strict-verdicts`, `goal@traceable-verdicts`, `goal@durable-record`, `goal@complete-stop`, `goal@resumable-campaigns` and `goal@campaign-history`; and the title and body of `goal@early-results`. The head of the home is byte-identical to round 2's text.
- G24's answer moved the bound into the goal's title. The head still states the bound too, as before.

**Answered questions I did not report again.** The current text carries each of these answers: HD1/G24, SV1/G26, TV1/G27, DR1/G28, CS1/G29, RC1/G30, RC2/G31, ER1/G32 and CH1/G33. Where a finding below comes near one of them, it is on a case that answer did not reach, and I say why.

**A limit of the record.** For G24 to G33 the record holds only a short label of each default ("as put in the conversation"), not the default's full wording. Where a finding turns on what a default said, I quote the label and name what it does not show. If the full default put to the owner covered the case, the drafter can close that finding from the conversation.

#### Head of the home

Old wording, unchanged since round 2, and not reworded. HD1 and HD2 were answered by G24. No new finding.

#### `goal@reuse-across-projects`

**RA2. Rule 3, `asks`, `intent`. New wording.**
- Title: "Any project of executable programs whose validation is made of campaigns, studies and tasks can use ventus".
- The words "project of executable programs" can be read two ways:
  - (i) the project's own product is executable programs;
  - (ii) the validation runs executable programs, whatever the project's product is.
- The case where they differ was listed in round 2's HD2: "a library with no executable of its own, validated through driver programs the project writes for its studies".
  - Under (i) the library is out of scope.
  - Under (ii) ventus must serve it.
- The record's label of G24, "the head bounds the reuse goal; programs run without interaction", does not say how this case lands. So the record does not hold it as answered.
- The head's "projects made of executable programs that take inputs and produce outputs" reads the same two ways.

**RA3. Rule 3, `asks`, `intent`. New wording.**
- Body: "The project's programs run without a person interacting with them, and produce their outputs as they run."
- "as they run" can be read two ways:
  - (i) the outputs come from the run itself, with no later step by a person;
  - (ii) the outputs appear one by one during the run, not only at its end.
- Case: a solver that writes all of its outputs only when it exits.
  - Under (i) it is in scope.
  - Under (ii) it is out of scope, and a design could rely on outputs being written while the program runs, for example to serve `goal@early-results`.
- Rule 4 on the same clause: G24's label covers "programs run without interaction" and does not show "produce their outputs as they run". If the default put to the owner did not hold this clause, what it requires and rules out has not been shown to the owner.

**RA4. Rule 4, `asks`, `intent`. Old wording: the body's last sentence is unchanged since round 2. The finding is on how G25's answer is applied.**
- Goal: "the project provides it by describing its studies or by writing an adaptation, without changing how its programs are written, built or run."
- G25's default (label): "POSIX-like hosts only, Windows out of scope". Answer: "G25: windows is not out of scope." The record adds: "G25's answer leaves `goal@reuse-across-projects` without a host assumption." The brief says the same.
- Round 2's RA1 put two cases: "a project whose programs run only on Windows, or only on a platform other than the hosts ventus supports". The owner's answer covers Windows.
- Taking "no host assumption" for every platform generalises from that answer. The goal then requires ventus to run tasks on any platform at all. Case: a project whose programs run only on a platform that is neither POSIX-like nor Windows, such as a bare-metal embedded target or a vendor operating system.
- Under rule 4, what that generalisation requires is shown to the owner before the ruling.
- For information, not a finding: whether ventus itself must run on Windows, or only drive tasks on Windows hosts through an adaptation, is a question of means that the goal leaves open.

#### Boundary block: `goal@reuse-across-projects`

- **Asks of future work.** A ventus that any project of executable programs can use, if its programs run without interaction and its validation has the campaign/study/task shape. Everything ventus needs comes from the project's description of its studies or from an adaptation.
- **Requires:**
  - no assumption of the project's language, build system, file layout, environment or vocabulary;
  - no change to how the project's programs are written, built or run;
  - support for projects whose programs run on Windows (G25).
- **Admits:**
  - any form of description, and any way a project writes its studies (S6);
  - an adaptation of any size;
  - ventus orchestrating from one platform while tasks run on another.
- **Rules out:**
  - interactive or graphical programs that need a person, as the project's means of producing outputs (G24);
  - a ventus that carries a project's vocabulary, or needs the project to restructure its programs;
  - a ventus limited to POSIX-like hosts (G25).
- **Cases the owner may not intend:**
  - RA2: a library validated through driver programs;
  - RA3: a program that writes its outputs only at exit, under reading (ii);
  - RA4: platforms other than POSIX-like and Windows.
- **Siblings:**
  - the head: it states the same bound in other words, "that take inputs and produce outputs". The two agree.
  - `goal@easy-adaptation`: it shares the aspect "how its studies are found, prepared and run". Both can be met.
  - `goal@unattended-campaigns`: "without a person interacting" agrees with it.
  - `goal@early-results`: RA3 under reading (ii).

#### `goal@easy-adaptation`

Conforming. Old wording, not reworded, so no boundary block.

#### `goal@strict-verdicts`

**SV2. Rule 4, `asks`, `intent`. New wording.**
- Goal: "No check is looser than the project declared. A result agrees with its reference only when they are identical, unless the project declared a looser comparison for that result. A result missing on either side is shown, never passed over: one missing from the campaign fails the verdict".
- The comparison rule has an exception for what the project declared. The missing-result rule has none.
- Case: a project that declares a result optional, or one produced only under some condition. For example, a convergence study whose finest mesh level is produced only where memory allows. Under the text, its absence always fails the study's verdict, whatever the project declared. So the goal rules out declaring a result optional.
- The title, "never more lenient than the project declared", reads as if a declaration could set this.
- G26's label, "missing from the campaign fails", answered SV1, which was about a result missing from the reference. It did not reach a declared-optional result.

#### Boundary block: `goal@strict-verdicts`

- **Asks of future work.** Checks never looser than declared, identity as the default comparison, and missing results shown, with a fixed effect on the verdict.
- **Requires:**
  - identity unless the project declared a looser comparison for the result;
  - a result missing from the campaign fails the study's verdict;
  - a result missing from the reference is shown as new.
- **Admits:**
  - a project's own comparison, counting as a declaration (G8);
  - a new result passing the study while it has no reference (G26);
  - results declared as context.
- **Rules out:**
  - a default comparison looser than identity;
  - a missing result that goes unreported;
  - a study passing while one of its results is missing from the campaign;
  - a verdict made more lenient by anything not declared, an approval included.
- **Cases the owner may not intend:** SV2 (declared-optional results). For information: a stopped campaign that is never resumed fails every study with missing results.
- **Siblings:**
  - `goal@traceable-verdicts`: shared object, no conflict;
  - `goal@trust-before-time`: ranks this goal above time;
  - `goal@complete-stop` and `goal@resumable-campaigns`: a stop leaves results missing, and both can be met;
  - `goal@human-approval`: an approval that turned a failure into a pass is ruled out here, and that goal does not require one. For information.

#### `goal@traceable-verdicts`

Conforming. "named so that the check can be reproduced" carries G27's default, "the verdict names enough".

#### Boundary block: `goal@traceable-verdicts`

- **Asks of future work.** Every verdict names, for each result, what was compared with what, the project version of each side, and the comparison or criterion with its version and options.
- **Requires:** those names on every verdict, enough to reproduce the check.
- **Admits:**
  - recording more, such as ventus's version;
  - a comparison version that is no longer runnable later (reading (i) of TV1, per G27);
  - a reference side held outside the record.
- **Rules out:** a verdict with no account of how each result was checked.
- **Cases the owner may not intend:** none found.
- **Siblings:**
  - `goal@strict-verdicts`;
  - `goal@durable-record`: the reference side may sit outside the record, and both can be met;
  - `goal@resumable-campaigns`: a resume that reruns or refuses keeps one project version per study. A comparison version that changes between stop and resume is named per result here. For information.

#### `goal@durable-record`

**DR2. Rule 3, `asks`, `intent`. New wording.**
- Goal: "The record holds the logs ventus writes and those the project declares. Outputs and logs a project does not declare may stay outside the record."
- Case: ventus captures a task's standard output into a file, and the project does not declare it. Round 2's case of a solver whose standard output is several gigabytes is one.
- Two readings:
  - (i) the captured file is a log ventus writes, so the record must hold it whole;
  - (ii) it is the program's undeclared log, which ventus only redirects, so it may stay outside.
- A design that captures task output moves differently under each reading.
- G28's label, "logs under the rule of outputs", points to (ii). The words "the logs ventus writes" admit (i).

#### Boundary block: `goal@durable-record`

- **Asks of future work.** A record that stays complete and readable when moved, copied or archived, and whose report opens in a web browser with no server and without the project's environment.
- **Requires:**
  - declared results, verdicts and report inside the record;
  - the logs ventus writes and the declared logs inside the record;
  - the report opens in a browser with no server.
- **Admits:**
  - undeclared outputs and logs left outside the record;
  - a server that serves the record in addition (G21);
  - copies sent to a central server.
- **Rules out:**
  - a report that needs a running server, ventus itself (G10) or the project's environment;
  - declared results or logs that live outside the record.
- **Cases the owner may not intend:** DR2 (captured task output under reading (i)).
- **Siblings:**
  - `goal@trust-before-time`: ranks it above time;
  - `goal@human-approval`: approvals kept apart (G12);
  - `goal@easy-adaptation`: displays;
  - `goal@traceable-verdicts`: the reference side outside;
  - `goal@campaign-history`: a record the people do not choose to keep is not in the history. Both can be met.

#### `goal@unattended-campaigns`

Conforming. Old wording, not reworded.

#### `goal@complete-stop`

Conforming. "whether running or still waiting in a queue" carries G29's default, "queued work withdrawn".

#### Boundary block: `goal@complete-stop`

- **Asks of future work.** A stop that reaches all of a campaign's work on every computing resource, queued work included.
- **Requires:** after a stop, no task keeps running and no queued task starts later, wherever it runs.
- **Admits:** finished work kept for a resume, and any stopping mechanism per resource.
- **Rules out:**
  - a stop that leaves work running;
  - a stop that leaves work queued in a cluster's scheduler, to start later.
- **Cases the owner may not intend:** none found.
- **Siblings:**
  - `goal@resumable-campaigns`: a stop is a cause of interruption;
  - `goal@easy-adaptation`: each resources adaptation has to support the stop;
  - `goal@campaign-ends-early`: placement left to a scheduler, whose queue is reached here;
  - `goal@strict-verdicts`: missing results after a stop fail. For information.

#### `goal@resumable-campaigns`

**RC3. Rule 3, `asks`, `intent`. New wording.**
- Goal: "A resume never mixes, without saying so, work done on two versions of the project: where the project changed, the work it touches runs again, or the resume is refused."
- The first clause admits a mix that is stated. The clause after the colon allows only a rerun or a refusal.
- Case: the project changed between the stop and the resume, the change touches finished work, and the user wants to keep that work, with the verdict stating that it mixes two versions.
  - Under the first clause this is admitted.
  - Under the second it is ruled out.
- G31's label, "a resume never silently mixes versions", reads like the first clause. If the full default did not state rerun-or-refuse, the second clause also rules out a case the owner's answer admits (rule 4).

#### Boundary block: `goal@resumable-campaigns`

- **Asks of future work.** Resumption after a stop, a crash of ventus or a reboot of any host the campaign uses, keeping finished work, and never mixing project versions without saying so.
- **Requires:**
  - finished work survives the three causes, on any host the campaign uses, compute nodes included (G30), and is not run again;
  - where the project changed, the work the change touches runs again, or the resume is refused.
- **Admits:**
  - rerunning interrupted work;
  - a resume the user starts by hand;
  - keeping finished work that a change does not touch;
  - a comparison or criterion version that changed between stop and resume, which `goal@traceable-verdicts` names per result.
- **Rules out:**
  - a resume that runs untouched finished work again;
  - a silent mix of project versions;
  - under the second clause, a stated mix as well (RC3).
- **Cases the owner may not intend:** RC3.
- **Siblings:**
  - `goal@trust-before-time`: RC2 is settled by G31, and the two agree;
  - `goal@traceable-verdicts`;
  - `goal@complete-stop`;
  - `goal@strict-verdicts`: a refused resume leaves results missing, which fail. For information.

#### `goal@campaign-ends-early`

Conforming. Old wording, not reworded.

#### `goal@early-results`

Conforming. The title now states the outcome (G32). The body ranks the campaign's end first, as G1 answered.

#### Boundary block: `goal@early-results`

- **Asks of future work.** An order of work that lets a user learn early how much of a campaign is failing, as far as that does not delay the campaign's end.
- **Requires:** early knowledge of the share of failures, where it costs the end nothing.
- **Admits:**
  - short studies first;
  - a sample of long studies first;
  - any way of showing results during the run.
- **Rules out:** bringing results forward at the cost of the campaign's end.
- **Cases the owner may not intend:** none found.
- **Siblings:**
  - `goal@campaign-ends-early`: ranked first by this goal's own qualifier (G1);
  - `goal@trust-before-time`: ranked above it (G18);
  - `goal@reuse-across-projects`: RA3 under reading (ii).

#### `goal@trust-before-time`

Conforming. Old wording, not reworded.

#### `goal@campaign-history`

Conforming. "the campaigns the people working on a project choose to keep" carries G33's default.

#### Boundary block: `goal@campaign-history`

- **Asks of future work.** A store of the campaigns the people of a project choose to keep, a comparison of any two of them, and each study's history shown to those people.
- **Requires:**
  - the chosen campaigns' results are kept;
  - any two of them can be compared;
  - each study's history over time is shown to the people working on the project.
- **Admits:**
  - any rule for who chooses;
  - deleting side campaigns (the owner's server statement);
  - a central server with local records kept (G21).
- **Rules out:** nothing beyond failing what it requires.
- **Cases the owner may not intend:** none found.
- **Siblings:**
  - `goal@durable-record`: records are the input, and both can be met;
  - `goal@human-approval`: an approval may outlive the results of a campaign not kept. Both can be met. For information.
  - the head: "keep track of how they change over time".

#### `goal@human-approval`

Conforming. Old wording, not reworded.

#### Met outside the task

None.

#### Decided

- I took the old/new split from the scratchpad snapshot `goals-round2.md`, after checking four of round 2's quotations against it.

#### Counts

6 findings, all `asks`, all `intent`.

| finding | goal | rule | wording |
| --- | --- | --- | --- |
| RA2 | `goal@reuse-across-projects` | 3 | new |
| RA3 | `goal@reuse-across-projects` | 3 | new |
| RA4 | `goal@reuse-across-projects` | 4 | old |
| SV2 | `goal@strict-verdicts` | 4 | new |
| DR2 | `goal@durable-record` | 3 | new |
| RC3 | `goal@resumable-campaigns` | 3 | new |

- **By rule:** rule 3: 4 (RA2, RA3, DR2, RC3); rule 4: 2 (RA4, SV2).
- **By route:** settled 0, intent 6, contradiction 0.
- **By grade:** blocks 0, asks 6, minor 0.
- **Blocks on old wording:** none.

**Conforming:** the head, `goal@easy-adaptation`, `goal@traceable-verdicts`, `goal@unattended-campaigns`, `goal@complete-stop`, `goal@campaign-ends-early`, `goal@early-results`, `goal@trust-before-time`, `goal@campaign-history`, `goal@human-approval`.

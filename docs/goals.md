# Goals

What ventus is for. ventus serves projects whose validation runs executable programs that take
inputs and produce outputs: it helps validate those outputs, and keep track of how they change over
time.

The goals share these words. A **campaign** is one run of a selection of a project's studies. A
**study** is a unit of validation work that the project defines, split into **tasks**, pieces of
work of which some may need others to finish first. A study produces **results**, its outputs. The
project declares, for each study, the results it expects and which of them are **checked**: each
checked result is compared with the matching result of a **reference**, such as an earlier campaign,
or judged by a criterion the project declares, such as an error bound. A study's **verdict** says
whether its checked results pass their checks. The **computing resources** of a campaign are the
cores, memory and other resources it is given to run its tasks, on one host or on several. A
**backend** is what adapts ventus to a project or to computing resources, serving ventus behind an
interface.

## Any project whose validation runs executable programs and is made of campaigns, studies and tasks can use ventus, which asks of it only what is easy to provide `##reuse-across-projects`

The project's programs run without a person interacting with them, and produce their outputs by
running. A project brings its studies, how to find, prepare and run them, and which results they
produce and which of them are checked. ventus assumes no language, build system, file layout,
environment or vocabulary of the project. What ventus asks of a project is easy to provide: the
project provides it by describing its studies or by writing a backend, without changing how its
programs are written, built or run.

## Anyone can adapt ventus to their project and their computing resources, in any language `##easy-adaptation`

Two things are adapted:

- a project: how its studies are found, prepared and run, and which results they produce;
- the computing resources that run the tasks, from one workstation to a cluster with a scheduler
  of its own.

A backend needs no change to ventus, and can be written in any programming language.

## A verdict is never more lenient than the project declared `##strict-verdicts`

No check is looser than the project declared. A checked result agrees with its reference only when
they are identical, unless the project declared a looser comparison for that result. A checked
result missing on either side is shown, never passed over: one missing from the campaign fails the
verdict, unless the project declared it optional, and one missing from the reference is shown as
new.

## A verdict says how it was reached `##traceable-verdicts`

Every verdict says how each checked result was judged: what was compared with what, the version of
the project that produced each side, and the comparison or criterion used, at which version and
with which options, named so that the check can be reproduced.

## A campaign's record is self-contained and durable `##durable-record`

The record of a campaign that has ended, whether it ran to its end or was stopped, its declared
results, verdicts, logs and report, stays complete and readable when it is moved, copied or
archived, save the parts that the people who manage the project removed, which it shows as removed.
Its report opens in a web browser, with no server running and without the project's environment.
The record holds ventus's own logs and those the project declares. Outputs and logs a project does
not declare may stay outside the record. A copy of a record that a service received only in part is
no such record, and is shown as incomplete.

## A long campaign runs to its end without the user's session `##unattended-campaigns`

A campaign that takes days runs to its end without the user's session staying open.

## A campaign can be stopped at any time, all of its work stopping with it `##complete-stop`

A stop reaches all of the campaign's work, wherever it runs, whether running or still waiting in
a queue.

## An interrupted campaign resumes without running again what had finished `##resumable-campaigns`

Work interrupted, by a stop, a crash of ventus or a reboot of any host the campaign uses, can be
resumed, and what had finished before the interruption is kept, not run again. A resume never
mixes work done on two versions of the project: where the project changed, the work it touches
runs again, or the resume is refused.

## A campaign ends as early as its computing resources allow `##campaign-ends-early`

The goal is the order and the placement of the work, not the speed of each step. Placement may be
left to a scheduler the computing resources come with.

## A user learns early in a campaign how much of it is failing, as far as that does not delay its end `##early-results`

Where bringing results forward would make the campaign end later, the campaign's end comes first.

## Trust in a verdict and a self-contained record come before the time a campaign takes and the order its results come out in `##trust-before-time`

Where ending a campaign earlier, or bringing results out earlier, would make a verdict less
trustworthy, or a campaign's record less complete or less self-contained, the verdict and the
record come first, whatever the time saved.

## ventus keeps the history of a project's campaigns `##campaign-history`

Beyond one campaign, ventus keeps the records of the campaigns the people working on a project
choose to keep, compares any two of them, and shows them the history of each study's declared
results over time. The people who manage a project can remove any of its kept campaigns, or part of
one, wherever ventus keeps it for them: the removal erases it there, and nothing a campaign sends
afterwards brings it back; a campaign that loses a part shows that a part was removed.

## ventus collects people's approval of results, and keeps it over time `##human-approval`

The people working on a project can approve a study's results, as a whole or one checked result at
a time. The approval states of each study are kept and shown over time in the history, whose state
is the one that holds; a campaign's record may carry a copy of them. An approval of a campaign's
results is kept as long as that campaign is.

## One deployment of ventus can serve many projects and the people who work on them, each person seeing and acting only on what they are allowed to `##shared-service`

ventus can be deployed as a lasting service that keeps, for many projects at once, the history of
their campaigns and the approvals of their results, and that receives what a campaign reports while
it runs and once it has ended. People and groups of people are given access to projects, and a
project may let anyone read it, with no account; the service lets each person see, keep and approve
only what that access allows.

The people who run a deployment can bound the storage each project uses. At its bound, until storage
is freed or the bound is raised, the service keeps no new campaign of that project, and no more of a
campaign still reporting, which it shows as incomplete; the service never drops or cuts, on its own,
what is kept to meet the bound.

A campaign needs no service to run, and reports to one only when it is given one and the means to
prove it may.

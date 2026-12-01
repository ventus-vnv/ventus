# Design

How ventus is built, and why: the decisions that shape the project as a whole and the layout of its
Components. Each Component's own decisions are in its own design home.

## Layout of the project

### The maintenance crate `xtask`, a workspace member never published, serves the checker, the gates and the mutation tool at the version the project pins `##maintenance-crate`

`xtask` serves the project's developers, not its consumers. It depends on `knowledge-architect`,
`knowledge-architect-gates` and `knowledge-architect-mutate`, each pinned with `=` to the version
that `checker-version` in knowledge-architect.toml names, and serves them as `cargo klarch`,
`cargo x gates` and `cargo x mutate`, through the aliases of `path@ventus@.cargo/config.toml`. What
the gates command decides is `design@xtask@one-gates-verdict`.

The pin holds per checkout: `path@ventus@Cargo.lock` records the exact versions, and every command of
the checker but `init` refuses to run when the binary's version differs from the manifest's. This
relies on the checker working as intended.

The knowledge-architect workflow asks every Rust project for this crate
(`skill@knowledge-architect-setup@pin-the-checker`). ventus is one: the owner plans its core in
Rust, a premise that is the owner's report until the core is built. The nearest rival, the binary
installed with `cargo install --root` into a directory of the project's own, is the shape the
workflow gives a project with no Rust; it would make ventus build and pin the checker apart from
the workspace its core will live in.

## Development policies

### A mechanical task the project's own instructions require at a recurring moment is a command of xtask `##mechanical-tasks-as-commands`

A task that needs no judgement and takes several steps; that is local to the project, being one its
own instructions require or the procedure they fix for one the installed workflow requires; and that
comes at a recurring moment, such as each commit, each reword or each merge, is written as a command
of `xtask`, so that it runs the same way each time. The nearest rival, the steps written as prose in
an instruction, is carried out by a session that can skip or reorder one. A task that the installed
workflow requires of every project, with no procedure of the project's own, is the workflow's to
automate. The part of a task's procedure that the workflow ships is not local once it ships; until
then the local command stays.

### Until the first release, no change keeps compatibility with what ventus wrote or spoke before `##no-compatibility-before-release`

Until the owner releases a first version of ventus, a change to ventus keeps nothing compatible with
earlier states of it: not the records and references of campaigns, not the protocol between ventus
and its backends, not its public interfaces. What a change owes under this decision is stated in
the root CLAUDE.md, `instructions@no-compatibility`.

The owner chose to support nothing built against ventus before its first release over supporting
it, which would mean keeping compatibility for it; no goal ranks the two. Supporting nothing lets a
shape be replaced as soon as a better one is found, so the shapes, the protocols and the interfaces
converge sooner toward something more powerful and easier to use. A project that builds on ventus
before that release, such as another project's backend linking a crate of ventus, does so with no
support, and `path@ventus@README.md` states it. The
rival, keeping compatibility from the start, would pay for migrations, version negotiation and
readers of old formats on shapes still expected to change.

It rests on two premises: no version is released, and the owner's choice stands, which the README
states in its section "Support before the first release". At that release, the owner announces the
level of support ventus gives to new versions and to migrations. The release ends the decision, and
when it happens is the owner's call (`issue@ventus@first-release-ends-no-compatibility`). It strains
no goal: `goal@durable-record` asks that a campaign's record stays readable when moved, copied or
archived, which its static report keeps; it does not ask that a later state of ventus can use that
record.

## Origin of the project

### What ventus ships reads nothing the earlier Python tool wrote `##no-reader-for-earlier-tool-records`

No part of what ventus ships reads, imports or converts the records, references or outputs that
vnv-pipeline, the tool ventus comes from, wrote. A project that holds such outputs brings them as a
reference through its own backend, as a consumer project does any reference of its own
(`instructions@consumer-projects`). A measurement kept apart from what ventus ships, such as a
replay of timings that tool recorded, reads them and is not concerned: on the owner's word, the
decision is about what ventus ships.

The argument is the owner's: a project that migrates from that tool can bring its old outputs
through its own way of supplying references, so ventus needs no reader for them. It rests on a
premise not yet built: that a project's backend can supply a reference, which
`milestone@plans@backend-protocol` designs as #reference-supply and
`issue@ventus@checks-and-references` builds; if no such route exists, this decision is argued
again. In the session's reading, the rival, a reader of that tool's formats inside ventus, would
also tie what ventus ships to one project's history, which
`goal@reuse-across-projects` argues against by asking that ventus assumes no project's vocabulary.
Unlike `design@ventus@no-compatibility-before-release`, it does not end at the first release: on
the owner's word, it holds whether or not a version is released.

### ventus carries over no code of the earlier Python tool `##no-code-from-vnv-pipeline`

ventus is written from no code of vnv-pipeline, the Python tool built inside TrioCFD from which it
comes. Its record is source material instead, sorted into ventus's record
(`issue@ventus@vnv-pipeline-inventory`).

The earlier code is Python, runs studies as one in-process unit with project backends imported as
modules, and hard-codes one project in places; the owner plans ventus's core in Rust, around a graph
of tasks and backends that run as separate processes (`goal@easy-adaptation`: a backend can be
written in any language, with no change to ventus). The rival, starting from a copy of the earlier
code, would carry a shape the planned core replaces. The earlier tool stays available in the TrioCFD
repository. The session proposed this as its default, and the owner approved it.

## Vocabulary

### A program that ventus talks to over its protocol is called a backend `##backend-term`

Every text of ventus, its design homes, its documents, its issue entries and its code, calls a
program that ventus talks to over its protocol a **backend**. By the role it holds, it is a project
backend, an executor backend or a comparator backend, and one program may hold several roles.
"adapt" is used only as a verb, for the act: anyone adapts ventus to a project, to computing
resources or to a kind of result by describing a project's studies or by writing a backend. The
goals use the word too, in `goal@reuse-across-projects` and `goal@easy-adaptation`, in its general
meaning: a program that serves another behind an interface, a meaning that holds without ventus.

It derives from `goal@easy-adaptation`: anyone adapts ventus, so the name of what they write is one
a developer reads at once. On the owner's argument, "backend" is such a word, and it is the word the
earlier tool used for the same programs; the nearest rival, "adapter", which the session proposed,
is no general term for them, on the owner's report of never meeting it in that sense
(`rejected@ventus@adapter-term`). "adaptation", the session's word while the goals were drafted,
lost with it (`rejected@ventus@adaptation-term`), and so did "plugin"
(`rejected@ventus@plugin-term`). The goals keep the word on the owner's ruling that it is a generic
term, so that it meets the goal standard's rule that a goal names no part whose existence comes from
a design choice (`skill@knowledge-architect-goal-setting@goal-or-not`). Both premises are the
owner's: if "backend" turned out not to be read at once, or not to be generic, the term would be
argued again, in the goals through `skill@knowledge-architect-goal-setting`.

### The backend that adapts kinds of artifacts is called a comparator backend, after the comparators it declares `##comparator-backend-term`

Of the three roles, the one that adapts a kind of artifact, how it is compared and shown, is the
comparator role, and a backend that holds it is a comparator backend.

The name states what such a backend provides: comparators, each declared under a kind name, a kind
existing as soon as one comparator names it, so that a kind with no comparator is never declared.
That shape is the comparator role of `milestone@plans@backend-protocol` (#comparator-role), which the
owner proposed; if a backend of this role came to provide anything beside comparators, the name
would be argued again. Among the names the owner offered, the session chose "comparator backend"
over "artifact backend", which reads as a program that produces artifacts
(`rejected@ventus@artifact-backend-term`), and over "artifact provider", since in the Language
Server Protocol a provider is a capability inside one server, and a second word for one concept
would follow (`rejected@ventus@artifact-provider-term`); no goal ranks the three, and the owner
approved the choice. "kind backend" reads poorly, on the owner's word
(`rejected@ventus@kind-backend-term`).

### A result that the project selects for checking is called an artifact in the design, and a checked result in the goals `##artifact-term`

The design homes, the documents, the issue entries and the code of ventus call a checked result an
**artifact**: an output of a study that its project declares for checking, with its kind and its
comparator. An output the project does not declare for checking is no artifact. The goals keep the
general words: a study produces results, its outputs, and the project names which of them are
checked (`register@goal`, its head).

It derives from `goal@strict-verdicts`, which binds only the checked results: the design names
those apart from the other outputs a study produces. On the owner's argument, "result" is too wide
for the design, since a project checks a selected set of its outputs, each of a given kind with a
given comparator, not every output; and the goals keep a generic word, as the goal standard asks of
a goal's words. The nearest rival, "result" in the design as in the goals, conflated the two
(`rejected@ventus@result-term-in-design`).

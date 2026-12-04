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

### A crate the project publishes or means to publish lives under `crates/`, and no other crate does `##crates-directory`

A crate that ventus publishes or means to publish lives in a directory of its own under `crates/`,
named by what it does, and its Component is named by that basename. The first is the protocol
crate, `path@ventus@crates/protocol/`, the Component `protocol`: it is built for other projects'
Rust backends to link (`design@ventus@protocol-crate`), so the project means to publish it, and its
publication to a registry waits for the owner's word. A crate the project never means to publish,
such as the maintenance crate `xtask` (`design@ventus@maintenance-crate`) or a package that serves
only the project's tests, lives outside `crates/`. How a package under `crates/` is named is
`design@ventus@package-prefix`.

The argument is the owner's: the later items plan several crates beside the protocol crate, and with
one directory per crate at the root, the root would list each of them beside the project's own
files. Which crates go under `crates/` is the owner's choice: the owner chose to place there the
crates the project publishes, over every crate but `xtask`, which no goal ranks, as the owner's
usual practice. An argument or a fact that ranks the two reopens the choice. A crate the project
means to publish counts as one, as the protocol crate does: it is built for other projects to link,
and its publication waits only for the owner's word. The rival that keeps
every crate at the root loses to the argument above.

### A package under `crates/` is named `ventus-` followed by its directory's name `##package-prefix`

The package of a crate under `crates/` (`design@ventus@crates-directory`) takes the name `ventus-`
followed by the basename of its directory, as `ventus-protocol` for `path@ventus@crates/protocol/`.

A package's name is what a consumer writes in its `Cargo.toml` and, with its hyphen read as an
underscore, in each `use` of its code. Such a crate is published or meant to be, and a name
published to a registry names one package there for every project, so it must be unique in the
registry. The nearest rival, the bare name of the directory, such as `protocol`, is a common word
that names nothing of ventus: a consumer that reads it does not learn which project the package
comes from, and any other project that publishes to the registry may take that word first.

### The protocol between ventus and its backends is a library crate of its own, which other projects' Rust backends link `##protocol-crate`

The Component `protocol`, the crate `ventus-protocol`, is the one home of the protocol between
ventus and its backends, on both its sides. It holds the protocol's messages, their framing, the
`initialize` handshake, the serving loop a Rust backend runs and the supervision of a backend
process that ventus's core is to run. It is written for ventus's core and for the backends ventus
ships, such as its local executor, which are to be written against it
(`design@ventus@builtin-through-protocol`), none of which exists yet; the shared mock backend and
the tool that tests a backend may use it, as `issue@ventus@testing-architecture` and
`issue@ventus@backend-testing-tool` decide; and a Rust backend of another project links
it, on the terms of `design@ventus@no-compatibility-before-release`. How the crate is built is its
own design home, `register@protocol@design`; where it lives is `design@ventus@crates-directory`, and
how its package is named is `design@ventus@package-prefix`.

It rests on the owner's report that the owner plans to use ventus in other Rust projects, whose
backends, written in Rust, could link the crates of ventus that ship the protocol's types and their
serialisation; if no Rust backend outside ventus were planned, the crate's public interface would be
argued again. One crate gives such a backend the protocol's types, their serialisation and a request
loop, where without it each Rust backend writes them again from the protocol's description, and can
drift from what ventus itself uses. A crate that other projects link is an interface others consume,
and a change to it follows `design@ventus@no-compatibility-before-release` like any other interface
of ventus.

It meets each default criterion of a Component. Its one purpose is the protocol between ventus and
its backends, on both its sides, which pays because a reader of the crate meets every rule a line
between the two sides obeys in one place, and a Rust backend links that and nothing of the core.
Its interface changes on its own: a new message, a new refusal of
the serving loop, or a change of how a backend process is started, handshaken or stopped touches
the crate, while a change of how the core orders and places tasks touches none of its items. It
has its own tests, in `path@protocol@tests/`, which drive the serving loop over byte streams and
the supervision against test backends, most of them served by the serving loop, so that each side
is tested against the other with no core built. Its decisions about that one domain are its own
design home, `register@protocol@design`, which a change of the protocol reads whole, and which no
decision about the core's tasks or record enters. Of the signals against a split: it depends on no crate of ventus, so it
makes no cycle, and each of its users adds one dependency, on it. A change of a message crosses the
boundary between the crate and its users, since a user builds the request or acts on the answer;
that does not prevail, since a Rust backend of another project links the protocol without ventus's
core, which only a crate of its own allows, and so that such a backend needs no change to ventus
(`goal@easy-adaptation`). The nearest rival, the supervision in a crate of the core, apart from the
serving loop, would put the writer and the reader of each line in two crates: a change of the
framing, of the envelope or of the `initialize` exchange would then touch both, and the supervision
could be tested against the serving loop only from the core's crate.

### A backend that ventus ships may use only the protocol crate's public backend API, as another project's Rust backend does `##builtin-through-protocol`

A backend that ventus ships, such as its local executor or its generic study backend, is to speak
the protocol as an external backend does: it implements the public backend API of
`design@ventus@protocol-crate`, the trait `Backend` that the function `serve` runs, and uses
neither the internals of ventus's core nor any item of the crate that an external backend cannot
use. The rule binds the crate too: it offers a backend of ventus nothing it does not offer an
external one.

It derives from `goal@easy-adaptation`, which asks that a backend needs no change to ventus: a
protocol feature built for a backend ventus ships is then one that every backend can use. Moving a
backend into ventus stays as simple as possible: a project's Rust backend, such as an executor for a
cluster's scheduler, moves into ventus with nearly no work, and one written in another language is
ported nearly one to one, rather than reimplemented with another logic. Every backend ventus ships
exercises the protocol from the first campaign, so a message the protocol lacks shows in ventus's
own work before an external author meets it. Its cost is a process and a serialisation for each
built-in backend. The nearest rival, built-ins called inside ventus's process through a Rust trait,
with external backends wrapped to fit it, makes calls cheaper, and its built-ins never exercise the
protocol. Were built-ins written against the core's internals, a project's Rust backend, written
against the public API, could not become a built-in unchanged.

### The backends ventus ships are inside the `ventus` binary, which starts one by spawning itself in a backend mode `##builtins-in-the-ventus-binary`

A backend that ventus ships, such as its local executor or its generic study backend, is code of the
`ventus` binary. ventus starts it as a process of its own, by running its own binary in a backend
mode, one role per process, as any program may serve either role chosen by its argv
(`design@protocol@program-may-serve-either-role`). A manifest names such a backend
`builtin:<name>` where it names another backend by its argv (`design@ventus@project-manifest`).
Installing ventus is installing one binary.

A backend ventus ships speaks the protocol as an external one does
(`design@ventus@builtin-through-protocol`), so it runs in a process of its own; shipping it inside
the binary removes the cost of installing it apart, which the nearest rival, one installed program
per built-in backend, adds for each backend ventus ships. The cost of a process and of a
serialisation for each built-in is the one `design@ventus@builtin-through-protocol` states.

## Configuring a project's backends

### A project names its backends in a TOML manifest, `ventus.toml`, whose relative paths are read from its own directory `##project-manifest`

A project names the backends ventus runs for it in a TOML file named `ventus.toml`. A backend is
given as an argv, or as `builtin:<name>` for a backend ventus ships
(`design@ventus@builtins-in-the-ventus-binary`). A relative path in the manifest is read from the
manifest's directory. An optional key `root` names the project's directory, by default the
manifest's, and each backend runs in that directory. The format has no version field
(`design@ventus@no-compatibility-before-release`). Which file an invocation reads is
`design@ventus@manifest-search`; how the manifest says which argv serves which role is
`issue@ventus@graph-engine-and-local-executor`'s, which builds its reader.

Each invocation of ventus inside a project stays one short command, as with Cargo or git, the
backends being named once in the project's files. A path read from the manifest's directory names
the same program wherever the user stands. The optional `root` lets a manifest written apart from
the project, in a scratch directory for instance, still start the project's backend in the
project's directory rather than in an empty one. The owner reported the uses the format serves: a
manifest at the project's root, in any directory, or in a scratch directory outside the project
when needed.
The rivals each fail one of these needs: the backends named by flags on every invocation make each
invocation long (`rejected@ventus@backends-as-flags`), and the backends named by environment
variables are in no file of the project and are lost from one shell to the next
(`rejected@ventus@backends-in-environment`). The manifest is a format each project writes, an
interface others consume.

### An invocation uses the nearest `ventus.toml` from its current directory upward, whole, or the one `--manifest` names, and prints its path before it starts anything `##manifest-search`

ventus looks for `ventus.toml` in the current directory, then in each parent directory, and uses the
nearest one it finds, whole, merged with no other. `--manifest <path>` names a manifest and skips the
search. Before it starts anything, ventus prints the path of the manifest it uses. A resume reads
no manifest of the project (`design@ventus@resume-from-the-record`).

The search lets a project write its manifest at its root or in a scratch directory, the uses the
owner reported (`design@ventus@project-manifest`), and run ventus from any directory below it. The
printed path makes visible a stray manifest of a parent directory picked up by the search. The
rival of a manifest at one fixed path, the project's root, fails the scratch directory
(`rejected@ventus@manifest-at-fixed-path`). The rival of layered manifests merged from several
directories needs every setting traced to the file it came from, and a merge rule written and
tested, while a small complete manifest serves a scratch directory
(`rejected@ventus@layered-manifests`); a need that a complete manifest does not serve reopens it.

### A backend's option values come from the manifest and from `-o`, and ventus checks and lists them by the backend's declarations `##backend-option-values`

The user sets the values of a backend's options in the manifest, under `[options.<role>]`, and
overrides one for a campaign with `-o <role>.<name>=<value>`; an option set nowhere takes its
default. ventus checks each value against the option's declaration
(`design@protocol@backend-options`) before the campaign starts, then sends the values in
`initialize`, where the backend refuses what only it can judge
(`design@protocol@option-values-in-initialize`). `ventus options` lists the options that the
manifest's backends declare. How ventus learns the declarations before it checks the values is
`issue@ventus@graph-engine-and-local-executor`'s.

The owner reported the need: a project's backend uses runtime options of the project, such as
which build of TrioCFD a TrioCFD backend runs. It derives from `goal@reuse-across-projects`, which
says that ventus assumes no vocabulary of the project: knowing no option by name, ventus reads each
from its declaration, and so can check, list and record every one
(`design@ventus@campaign-record`). `ventus options` lists them because an author would otherwise
read the backend's code to know what to set. The rival, free arguments passed to the backend
unparsed, leaves ventus able to do none of the three (`rejected@protocol@unparsed-backend-arguments`).

## A campaign's creation, record and resume

### A campaign that needs a capability one of its backends lacks is refused when it is created `##capability-refused-at-creation`

When ventus creates a campaign, it compares the features the campaign needs, such as supplying a
reference, with the capabilities each of its backends declares in its reply to `initialize`
(`design@protocol@backend-capabilities`), and refuses the campaign when a backend lacks one.
`issue@ventus@graph-engine-and-local-executor` builds the refusal with the first campaign.

A campaign that needs a feature a backend lacks cannot complete. Refused at its creation, it fails
before any work runs; the nearest rival, a request for the missing feature refused when it arrives,
fails the campaign after the work that came before that request, hours or days of it.

### A campaign's record keeps what the campaign ran with, as resolved `##campaign-record`

The record of a campaign keeps the manifest as resolved, with its path and each backend's resolved
argv; the values of the backends' options as resolved, defaults included; the selection of studies
as the user gave it and the list of studies it resolved to; the name and the version of each
backend (`design@protocol@backend-name-and-version`); the artifacts each study declared, those not
produced with their reasons (`design@protocol@not-produced-declared`); and the attachments, those
not produced with theirs (`design@protocol@study-attachments`). The record's layout is
`issue@ventus@run-record-and-provenance`'s.

It derives from three goals. `goal@traceable-verdicts` asks that a check can be reproduced, so the
record names the backends, their versions and the option values that the declarations it followed
came from. `goal@resumable-campaigns` asks that a resume never mix work done on two versions of the
project, so a resume reads what the campaign ran with from the record
(`design@ventus@resume-from-the-record`). `goal@strict-verdicts` asks that a checked result missing
from the campaign is shown, so an artifact not produced is recorded with why. A record that kept
the inputs as written, the manifest's argv unresolved or the selection without the studies it
resolved to, would leave a reader, and a resume, to resolve them again against a project that may
have changed. The environment is not recorded (`design@ventus@environment-not-recorded`).

### ventus records nothing of the environment it gives a backend, and the backend reports in `project/provenance` what it used of it `##environment-not-recorded`

A backend inherits ventus's environment (`design@protocol@backend-environment`), and no part of
that environment enters the campaign's record. What the backend took from it that a study's result
depends on, a resolved program's path and its SHA-256 for instance, it reports in
`project/provenance` (`design@protocol@project-messages`), which the record keeps.

The environment may hold secrets, which travel there rather than in options
(`design@protocol@options-hold-no-secret`), and a record that kept the environment would write them
into a file that is copied and archived (`goal@durable-record`). ventus cannot make a project
backend use a program it resolved before, but by comparing the provenance a resumed campaign's
backend reports with the recorded one it can refuse to mix the two
(`design@ventus@resume-from-the-record`). The earlier tool's guard, taking the program from its
record, needs ventus to know the program by name, which `goal@reuse-across-projects` rules out.

### A resume runs from the campaign's record, never from the project's current manifest, options or selection `##resume-from-the-record`

A resume looks for no manifest: it uses the recorded manifest, the recorded option values, and
accepts no new ones, and runs the recorded list of studies without resolving the selection again
(`design@ventus@campaign-record`). It compares the names and the versions that the backends give in
`initialize`, and the provenance they report (`design@protocol@project-messages`), with the
recorded ones. What follows a difference is `issue@ventus@detach-stop-resume`'s.

It derives from `goal@resumable-campaigns`, which asks that a resume never mix work done on two
versions of the project: a resume that read the manifest again from where it is started, or after
the manifest was edited, could start other backends, and a selection resolved again could pick
other studies from a changed project. Reading the record removes the question of what a changed
manifest means at resume.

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
premise not yet built whole: that a project's backend can supply a reference, which the protocol
gives as `project/reference` (`design@protocol@reference-supply`) and
`issue@ventus@checks-and-references` builds the behaviour of; if no such route exists, this
decision is argued again. In the session's reading, the rival, a reader of that tool's formats inside ventus, would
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
program that ventus talks to over its protocol a **backend**: in the design, the goals' backend,
what adapts ventus to a project or to computing resources (`register@goal`, its head), takes the
form of such a program. "adapt" is used only as a verb, for the act: anyone adapts ventus to a
project or to computing resources by describing a project's studies or by writing a backend.

It derives from `goal@easy-adaptation`: anyone adapts ventus, so the name of what they write is one
a developer reads at once. "backend" is such a word, and it is the word the earlier tool used for
the same programs. The nearest rival, "adapter", the owner judged no general term for these
programs, on the owner's report of never meeting it in that sense (`rejected@ventus@adapter-term`). "adaptation" names the act
of adapting ventus rather than the program that does it (`rejected@ventus@adaptation-term`).
"plugin" suggests code loaded inside ventus's process, which the design rejects: a backend is a
separate program that ventus talks to over its protocol (`rejected@ventus@plugin-term`). The
premise that a developer reads "backend" at once is the owner's report: if it turned out false, the
term would be argued again.

### A result that the project selects for checking is called an artifact in the design and the code `##artifact-term`

The design homes, the documents, the issue entries and the code of ventus call an output of a study
that its project declares for checking, with its kind and its comparator, both of which ventus
provides (`design@ventus@builtin-comparators-only`), an **artifact**, except where a text restates
a goal, which keeps the goal's words. An output the project does not declare for checking is no
artifact.

It derives from `goal@strict-verdicts`, which binds only the checked results: the design names
those apart from the other outputs a study produces. "result" is too wide for the design, since a
project checks a selected set of its outputs, each of a given kind with a given comparator, not
every output. That argument rests on the goals' words: a result is any output of a study, and the
project declares which results are checked (`register@goal`, its head). The nearest rival, "result"
in the design, would then name outputs that are not checked as well as those that are
(`rejected@ventus@result-term`).

## Checks and verdicts

### Kinds of artifacts and their comparators belong to ventus, and a project brings none `##builtin-comparators-only`

ventus provides the kinds of artifacts and the comparators of each kind. A project backend declares
each artifact of a kind ventus provides, and may name one of that kind's comparators and its
options; no message of the protocol declares a comparator, none asks a backend to compare, and the
protocol has no comparator role (`design@protocol@project-and-executor-roles`). A project's data
that no kind of ventus covers is reduced by its backend to a kind ventus provides; a check that only
the project can run, such as a classifier that is not deterministic, runs on the project's side and
is reported to ventus as its outcome.

It derives from `goal@campaign-history`, which asks ventus to compare any two kept campaigns: a
comparator that only the project holds cannot run between two campaigns kept by a service
(`goal@shared-service`), so every artifact of a project's own kind would escape that goal. The
argument covers a comparator run only in a project's local campaigns too, as soon as a service keeps
those campaigns, so the rule binds both. The owner reported a fear, as no expert of such projects,
that letting public users run the code of their own comparators on a shared service might be a
security risk hard to manage without a dedicated maintenance team. Without a comparator role, the
protocol loses a large part of its messages, on the side of the service and on the side of a
project, and a service never lacks a project's comparator to show a difference. The earlier tool
made the same choice: its kinds and comparators are its own, a project brings none, and its four
kinds, in the table of lines 1428 to 1433, cover what TrioCFD checks today
(`path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 1428 to 1450 on TrioCFD's branch
`next`).

Its cost: a project whose data no kind of ventus covers reduces it on its side, and a comparison
with a much older campaign then needs the reduced form to have been kept then. The owner judged that
ventus's kinds can be varied enough that most data reduces to one of them without a significant
loss: the owner's report, open to challenge.

The rivals: a comparator role of the protocol, through which a project brings comparators that
ventus runs (`rejected@ventus@comparator-role`), and comparators that a project runs only in its
local campaigns, their results kept and shown by a service (`rejected@ventus@client-side-comparators`),
each leaving a pair of kept campaigns that no project's comparator can compare. Comparators of a
project compiled to WebAssembly and run in a sandbox by ventus meet both "compares any two" and a
project's comparisons of its own, at the cost of languages that compile to WebAssembly only, of
comparators of field formats that link C libraries, such as MED or VTK, being hard to port, and of a
sandbox, a security surface to maintain alone. No comparator a project brings, over that shape, is
a fork's choice: the session ranked the cost of maintaining that sandbox alone above the cost of a
project reducing its data on its side, which no goal ranks. The owner reported judging a project's code run
on a service too large a security surface to maintain alone, and WebAssembly probably to reduce that
surface significantly. The shape is not built and is not rejected: it comes back when a project's
data fits no kind of ventus and reducing it on the project's side loses a comparison the project
needs.

### ventus's comparators are a library of ventus that its core and a service both link, and no backend compares `##comparators-in-core`

The comparators of ventus's kinds (`design@ventus@builtin-comparators-only`) are code of a library
of ventus, which ventus's core and a service of ventus (`goal@shared-service`) both link. No backend
compares and no role of the protocol is a comparator: ventus's code compares, in a task that an
executor backend runs like any other (`design@ventus@comparison-as-task`).
`issue@ventus@checks-and-references` builds the comparators.

A service compares any two kept campaigns (`goal@campaign-history`, `goal@shared-service`), so it
needs ventus's comparators as code it links, not as a program a run of ventus starts. The nearest
rival, a comparator role kept in the protocol and held by ventus's own backends alone, is a role no
external backend may hold, which `design@ventus@builtin-through-protocol` rules out: the protocol
offers a backend of ventus nothing it does not offer an external one
(`rejected@ventus@builtin-comparator-role`).

### A comparison is a task, which an executor runs, whose command starts the `ventus` binary in a comparison mode `##comparison-as-task`

ventus describes each comparison as a task (`design@protocol@task-description`), which an executor
backend runs like any task of the campaign. Its command runs the `ventus` binary in a comparison
mode, and it writes a result file, whose format is `issue@ventus@checks-and-references`'s.

A comparison of large fields can take as long as a study's run. As a task it is placed by the
scheduler, as `goal@campaign-ends-early` asks of all the work, and reached by a stop through its
handle, as `goal@complete-stop` asks; and it runs as soon as its artifacts exist, during the
campaign, which `goal@early-results` asks. A comparison run inside a long-lived process of ventus
would escape the scheduler and the stop, as work done inside a backend does
(`design@protocol@heavy-work-as-tasks`). Its cost is a result file besides the messages.

### A comparison takes the paths of an artifact's two sides and an output directory, never a run `##comparison-on-paths`

A comparison is given the path of the artifact on the campaign's side, the path of the artifact on
the reference's side, and the directory it writes its output to. It reads no run of ventus.

It derives from `goal@campaign-history`, which asks ventus to compare any two kept campaigns: a
comparison given paths runs between two kept campaigns, outside any run, as well as within one. A
comparison given a run could compare only within it.

### Either side of a comparison may be absent, and every comparator writes its display against an empty side `##one-sided-check`

Either path given to a comparison may be absent (`design@ventus@comparison-on-paths`). A comparator
says whether it needs a reference or judges one side alone by a criterion. Every comparator accepts
an absent side and still writes its display, showing the present side against an empty one. What
verdict a comparison with one side gives is `issue@ventus@checks-and-references`'s, and how the
report shows it is `issue@ventus@campaign-report`'s.

The goals' head says each checked result is compared with the matching result of a reference "or
judged by a criterion the project declares" (`register@goal`), and `goal@strict-verdicts` says a
checked result missing from the reference is shown as new. The nearest rival, a comparison of two
paths both present, can neither judge one artifact by a criterion nor show an artifact with no
reference side; a second comparison that judges one path would do both, where one comparison with
an absent side already does. The earlier tool's comparators also accepted no file for one side and
showed an added, removed or not generated artifact against an empty side
(`path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 1278 to 1308 and 343 to 349 on
TrioCFD's branch `next`).

### A comparison's display is written into the record as static files when the check runs `##display-at-check`

A comparison writes, in its result file's directory, a display of what it compared: an HTML fragment
and the files it uses, which ventus places in the campaign's report. Nothing runs to build a display
when the report is viewed.

`goal@durable-record` asks that a campaign's report opens in a web browser with no server running.
A report opened from disk cannot
load the result files, since Chromium refuses `fetch` of `file://` URLs by default, so the nearest
rival, a viewer run when the report is viewed, would have to embed the data at check time anyway.
That refusal is an assumption of the session, never measured; `issue@ventus@campaign-report`
checks it, and the decision is argued again if it turns false.

### An artifact whose project declared no comparator is compared as identical bytes, recorded as `ventus/bytes` at ventus's version, and no kind has a default comparator `##identity-in-core`

Where a project backend names no comparator for an artifact, ventus compares the artifact's two
sides byte for byte, and the record names that comparison `ventus/bytes`, at ventus's own version,
as it names any comparison (`goal@traceable-verdicts`). Byte identity is no kind: it is the check
that applies when none is declared, and no kind of ventus has a default comparator of its own.

`goal@strict-verdicts` says a checked result agrees with its reference only when they are
identical, unless the project declared a looser comparison for that result. Identity in a kind's
own terms would let two artifacts with different bytes agree with no looser comparison declared,
which the goal's sentence rules out, so no reading of the goal is taken. The nearest rival, a kind's
default comparator that calls itself exact, as the earlier tool's kinds had, would make ventus
trust a claim it cannot check (`rejected@ventus@kind-default-comparator`). Its cost: a project
names a comparator for every artifact whose bytes change from run to run, a PDF holding a date for
instance, or declares the file an attachment, which nothing checks
(`design@protocol@study-attachments`).

### A comparison takes its settings only from its comparator, the comparator's version and the options declared for the artifact `##comparison-depends-on-declaration`

No campaign option of ventus and no setting from outside the artifact's declaration, such as an
environment variable or a configuration file, reaches a comparator or loosens a comparison. Whether
a project backend may derive what it declares for an artifact from a value of its own options is Q1
of `issue@ventus@checks-and-references`.

`goal@strict-verdicts` admits a looser comparison only where the project declared it for that
result, and a campaign option set with `-o` is no declaration for an artifact: the nearest rival,
campaign options that set how ventus's comparators compare, would loosen checks that no artifact
declared (`rejected@ventus@kind-campaign-options`). Its cost: a setting a comparison needs is
declared as an option for each artifact it applies to.

### A comparison writes in its result file every fact it depends on and cannot choose `##comparison-reports-unchosen-facts`

A fact a comparison depends on and cannot choose, such as the version of an external tool it runs,
is written in its result file.

`goal@traceable-verdicts` asks that a check name the comparison, its version and its options so
that it can be reproduced, so a fact the check depends on beyond these is reported. The nearest
rival, a comparison that depends on such a fact and reports nothing of it, gives a verdict that
names its comparison, its version and its options and still cannot be reproduced once the fact
changes. Its cost: a fact the comparison cannot choose is only reported in the result file, never
controlled.

### ventus provides a kind `verdict`, through which a project reports the outcome of a check run on its side, with the check's name, version and options `##project-verdict-kind`

An artifact of the kind `verdict`, which a project backend declares like any other, holds the
outcome of a check the project ran on its side, the name, the version and the options of that check,
and an optional file of details. ventus runs no code of the project's check: a service shows the
recorded verdict and the check that gave it, and two kept campaigns are compared, for a `verdict`
artifact, by their recorded outcomes. The kind's contract is
`issue@ventus@checks-and-references`'s.

It serves a check only the project can run, such as a classifier that is not deterministic, which
`design@ventus@builtin-comparators-only` sends to the project's side. `goal@traceable-verdicts` asks
that each verdict name the criterion used, at which version and with which options: the nearest
rival, a plain boolean artifact, names none of them (`rejected@ventus@boolean-verdict-artifact`).
Its cost: a service cannot apply such a check again to an older campaign.

### The project selects its artifacts in what it declares for each study, and no campaign option removes one from the checks `##checks-selected-per-study`

Which outputs of a study are artifacts, and so checked, is part of what the project declares for
that study. A campaign checks every artifact the project declares for each of its studies, and no
option given to a campaign removes an artifact from the checks. Whether a campaign option may change
an artifact's declared comparison is another question, Q1 of `issue@ventus@checks-and-references`.

It reads `goal@strict-verdicts`, which asks that a verdict is never more lenient than the project
declared, with the goals' head, where the project declares, for each study, which of its results
are checked (`register@goal`). The reading taken: the selection of the checked results is a
declaration of the project for each study, which a campaign carries out. The rival reading: the
selection is made for each campaign, by whoever starts it. Under the rival, a campaign could leave
out a check that fails, and its verdict would pass where the project's declaration fails it, which
the goal rules out. If the goals' head stopped saying that the project declares the checked results
for each study, this decision would be argued again.

### Where the reference checked an artifact that the campaign no longer checks, the campaign's selection decides `##campaign-selection-decides`

When the project's declaration for a study, as the campaign runs it, no longer makes an output an
artifact, while the reference's declaration made it one, that output is not checked in the
campaign, and its study's verdict does not depend on it. The campaign shows it as no longer checked;
it is never dropped in silence.

It reads `goal@strict-verdicts`, whose words leave open which declaration binds a check where the
two sides of a campaign were produced by two versions of the project. The reading taken: the
declaration of the version that produced the campaign. The rival reading: a declaration carried by
either side, so that the output stays checked because the reference checked it. Under both
readings no check is looser than one the project declared, so the goal ranks neither: the session
chose the campaign's declaration over the reference's, which no goal ranks, and the owner approved
it by name. An argument or a fact that ranks the two reopens the choice.

That the output is shown stands on the goal's rule that a checked result missing on either side is
shown, never passed over: here the check is missing on the campaign's side, and silence would pass
over a check that the reference made.

## The shared service

### Only the ventus runner sends a campaign to a service, and the interface it sends through is documented for no other tool `##ingest-sources`

What a service of ventus receives of a campaign (`goal@shared-service`) is sent by ventus running
the campaign, started by hand or by a continuous integration, with a token given to it as a secret.
ventus documents no interface through which another tool sends a campaign to a service; an interface
the runner uses is not hidden, and a tool that uses it does so outside what ventus documents.
`issue@ventus@history-and-approval-server` builds the service.

`goal@shared-service` says a service receives what a campaign sends it, and says nothing of which
tools send. The nearest rival, an upload interface documented for any tool, makes the service
usable without the runner: a second product, with a goal of its own, whose upload format becomes an
interface others consume (`rejected@ventus@documented-upload-interface`). No interface documented
for other tools, over a documented one: the session ranked the cost of that second product and of
its upload format as an interface others consume above the cost of no tool but the runner using the
service as documented, which no goal ranks.

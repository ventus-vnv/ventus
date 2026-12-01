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
and its adaptations, not its public interfaces; nor does it keep compatibility with what the tool it
comes from wrote. A project that holds outputs of that tool can bring them as a reference through
its own adaptation.

The argument is the owner's: while no version is released, no consumer depends on a shape, so a
shape can be replaced as soon as a better one is found, and the shapes, the protocols and the
interfaces converge sooner toward what serves `goal@easy-adaptation` and
`goal@reuse-across-projects`. The rival, keeping compatibility from the start, would pay for
migrations, version negotiation and readers of old formats on shapes that are still expected to
change. The premise is that no version is released; the first release ends this decision, and when
it happens is the owner's call.
What a change owes under this decision is stated in the root CLAUDE.md, `instructions@no-compatibility`.

## Origin of the project

### ventus carries over no code of the earlier Python tool `##no-code-from-vnv-pipeline`

ventus is written from no code of vnv-pipeline, the Python tool built inside TrioCFD from which it
comes. Its record is source material instead, sorted into ventus's record
(`issue@ventus@vnv-pipeline-inventory`).

The earlier code is Python, runs studies as one in-process unit with project backends imported as
modules, and hard-codes one project in places; the owner plans ventus's core in Rust, around a graph
of tasks and adaptations that run as separate programs (`goal@easy-adaptation`: an adaptation can be
written in any language, with no change to ventus). The rival, starting from a copy of the earlier
code, would carry a shape the planned core replaces. The earlier tool stays available in the TrioCFD
repository. The session proposed this as its default, and the owner approved it.

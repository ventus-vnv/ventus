# Design

How xtask is built, and why. Its existence is argued in the root's design home,
`design@ventus@maintenance-crate`.

## Gates

### One command, `cargo x gates`, gives the verdict on whether a branch may merge `##one-gates-verdict`

The command runs every gate the project owes before a merge, in cost order: the rebase check when
asked with `--require-rebased`, formatting, compilation, the commit messages of the branch through
the checker, clippy with warnings denied, and the tests. It runs them all even when one fails,
writes each gate's full output under `target/gates/`, and exits non-zero when any fails. Continuous
integration runs the same command, so the verdict is taken from one list of gates wherever it is
taken.

The verdict is one exit code, so no output is filtered through a pipe to read it, which the
primer forbids chaining on (`primer@checker-model`). The nearest rival, continuous integration
listing its own steps, keeps a second list of gates that drifts from the one a developer runs.

### A mechanical task the project's own instructions require at a recurring moment is a command of xtask `##mechanical-tasks-as-commands`

A task that needs no judgement, takes several steps, is local to the project, and comes at a
recurring moment such as each commit or each merge, is written as a command of `xtask`, so that it
runs the same way each time. The nearest rival, the steps written as prose in an instruction, is
carried out by a session that can skip or reorder one. A task that the installed workflow requires
of every project, with no procedure of the project's own, is the workflow's to automate.

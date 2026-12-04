# Design

How xtask is built, and why. Its existence is argued in the root's design home,
`design@ventus@maintenance-crate`.

## Gates

### One command, `cargo x gates`, gives the verdict on whether a branch may merge `##one-gates-verdict`

The command runs every gate the project owes before a merge, in cost order: the rebase check when
asked with `--require-rebased`, formatting, the checker's document check, the commit messages of the
branch through the checker, clippy with warnings denied, the documentation built with warnings
denied, and the tests. By default it runs them all
even when one fails; with `--fail-fast`, which continuous integration passes, it stops at the first
failure. It writes each gate's full output under `path@elsewhere@target/gates/` and exits non-zero
when any fails. Continuous integration runs the same command, so the verdict is taken from one list
of gates wherever it is taken. This relies on the gates library working as intended.

The verdict is one exit code, so no output is filtered through a pipe to read it, which the
primer forbids chaining on (`primer@checker-model`). The nearest rival, continuous integration
listing its own steps, keeps a second list of gates that drifts from the one a developer runs.

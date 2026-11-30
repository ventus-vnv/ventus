# Design

How ventus is built, and why: the decisions that shape the project as a whole and the layout of its
Components. Each Component's own decisions are in its own design home.

## Layout of the project

### The maintenance crate `xtask`, a workspace member never published, pins the checker and holds the project's gates `##maintenance-crate`

`xtask` serves the project's developers, not its consumers. It depends on `knowledge-architect`,
`knowledge-architect-gates` and `knowledge-architect-mutate`, each pinned with `=` to the version
that `checker-version` in knowledge-architect.toml names, and serves them as `cargo klarch`,
`cargo x gates` and `cargo x mutate`, through the aliases of `path@ventus@.cargo/config.toml`.

The pin holds per checkout: `Cargo.lock` records the exact versions, and the `klarch` command
refuses to run when the binary's version differs from the manifest's. The nearest rival, a binary
installed with `cargo install`, is machine-wide unless given a directory of its own, so two projects
on one machine would share one version of the checker; and ventus is a Rust workspace, so cargo
already builds and locks the crate with no step of its own.

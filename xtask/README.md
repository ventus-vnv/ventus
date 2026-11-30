# xtask

The maintenance crate of ventus: it serves the project's developers and is never published. Run its
commands from anywhere inside the checkout:

- `cargo klarch <command>` runs the knowledge-architect checker at the version the project pins,
  such as `cargo klarch check`;
- `cargo x gates` runs every gate a branch must pass before it merges, and exits non-zero when any
  fails; `cargo x gates --help` lists its flags;
- `cargo x mutate` applies one mutation you write, runs a command against it and restores the file.

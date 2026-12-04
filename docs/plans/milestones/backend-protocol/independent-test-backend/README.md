# Slice 5 of the backend protocol: the independent test backend

The spec of slice 5 of `milestone@plans@backend-protocol`. Read the milestone document whole
before this spec, as `skill@knowledge-architect-planning@working-a-slice` says. The threads,
arguments, decided design and acceptance criteria it cites are items and sections of the milestone
document. This spec is harvested when its slice lands: its directory moves under the
milestone's harvested/ directory, frozen there, and leaves with the milestone.

## Builds

- **The independent test backend**, a Rust program in a package of its own, a member of the
  workspace in `path@ventus@Cargo.toml`. Its directory is `path@ventus@tools/independent-test-backend/`
  and its package `ventus-independent-test-backend`, on the owner's request when the slice started:
  a directory under `tools/`, an explicit name, such as `test-backend`, and the prefix `ventus-`
  for the package, which `design@ventus@package-prefix` does not require outside `crates/`. The
  session chose, among explicit names, the one built on the defined term "the independent test
  backend", which keeps it apart from "the test backend" of slice 2, whose binary target is named
  `test-backend`. The package is never published, so its directory is outside
  `crates/`, as `design@ventus@crates-directory` says. It belongs to no Component: its files are
  the root's own. By purpose it is a fixture of the tests of the Component `protocol`, but it cannot
  sit in that Component's directory, where a binary target would carry the dependencies of
  `ventus-protocol` and fire A1; and as a Component of its own it would take no decision, have no
  test of its own and no reason to change apart from the protocol, three of the four default
  criteria of `skill@knowledge-architect-component-creation@component-criteria` failed, the last
  of which is the sign that it is part of another Component. `issue@ventus@testing-architecture`
  may move it. The
  package does not depend on `ventus-protocol`, nor on any other package of the workspace. Its one
  dependency is `serde_json`, beside Rust's standard library: Rust's standard library has no JSON
  parser, so A1 admits a general JSON library. It uses `serde_json::Value` only: no derive, and no
  type that mirrors a type of ventus, so that it follows the JSON shapes the reference document
  states and not serde's conventions (`argument@backend-protocol@arg-125`). It serves the `project`
  and `executor` roles at the level the drafts of slice 4 allow, one role per process, as
  `thread@backend-protocol@roles-per-program` decides: the package holds two binary targets, one
  per role, and each replies to `initialize` with its role and answers each message of that role
  with a fixed valid answer. With one binary per role, no convention of argv selects the role, so
  the reference document needs to state none, and the writer's brief needs none beyond the files
  A2 allows: the brief names the two binaries and the role of each. The slice commits the change of `path@ventus@Cargo.lock` that the
  package makes.
- **It is written from the generated reference document alone.** Its writer is an agent the
  implementing session dispatches with only a copy of the generated reference files,
  `path@protocol@reference/protocol.md` and
  `path@protocol@reference/protocol.schema.json`, placed in a directory outside the
  repository, and the documentation of Rust's standard library and of `serde_json`; the agent works
  in that directory and is told to read nothing of the repository. Its harness gave it a shell
  that could reach the repository, so the isolation was the instruction, checked afterwards against
  the list of its tool calls, which read only the copy of the reference files and wrote only in its
  directories. The writer reports every fact it needed
  that the document did not state. The implementing session then moves the program into the
  package's directory, unchanged but for the package's manifest, which names the package, keeps the
  library's name the writer gave it, and forbids unsafe code as every package of the workspace
  does, and for the layout `cargo fmt` writes, which the gate `fmt` requires.
- **An integration test of the protocol crate** that drives the independent test backend through
  slice 2's supervision, one process per role: the handshake; each message of the role; the stop. The protocol crate
  cannot reach the binary through `CARGO_BIN_EXE_<name>`: the Cargo reference, section
  "Environment variables", sets it for the binary targets built with the integration test, which
  are the package's own, and that binary belongs to another package; the slice's audit confirmed this
  reading: a probe test of the protocol
  crate read `option_env!` of the other package's binary as `None` and of its own `test-backend` as
  its path. The test builds the two binaries with the cargo that builds it, `env!("CARGO")`,
  `cargo build -p` with the package's name, once per run of its file, into a target directory of
  its own under `CARGO_TARGET_TMPDIR`, which lies inside whatever target directory the outer cargo
  uses. The lock was measured: with cargo 1.99.1 on the owner's Linux machine, a build of the two
  binaries into the workspace's `target/`, from inside `cargo test`, did not wait on the outer
  build's lock, so the lock gives no reason for the directory of its own. The test is a file of its
  own, `path@protocol@tests/independent_backend.rs`, so that its build does not load the machine
  beside the timing-bound tests of `path@protocol@tests/supervision.rs`, which
  `issue@protocol@restart-test-intermittent` records failing under load: cargo runs one test binary
  at a time. The refusal of a wrong version is tested apart: slice
  2's supervision sends only the crate's version, so that test writes a raw `initialize` with another
  version to the process's stdin directly and reads its answer from its stdout.

Where the independent test backend lives, a fixture of this milestone's tests, may be moved by
`issue@ventus@testing-architecture`.

## Claims

1. **The handshake of each process names the role its binary serves.** Test: the integration test
   starts each of the two binaries of the independent test backend, and each `initialize` gets a
   reply with the backend's name, its version and that binary's one `role`. Shown to fail: mutate
   the independent test backend so that both binaries reply with the same role.
2. **Each message of each role is answered with a value of its type.** Test: every message of
   the role `project` to the project process, `project/reference` included since it declares the
   capability `reference`, and every message of the role `executor` to the executor process, each
   answer decoded into the protocol crate's type by `decode_result`, which refuses a member the type
   does not declare (`design@protocol@result-members-refused`), where `serde_json::from_value`
   would read a misspelled optional member as absent. Every message is sent, not one per role, so
   that A2 can fire through a test on each message the writer wrote from the document. Shown to fail: mutate one answer's
   field name in the independent test backend.
3. **A wrong version is refused with both versions.** Test: a raw `initialize` with another version,
   written to the process directly, bypassing slice 2's supervision, gets the error -32001 with
   `supported` and `requested`. Shown to fail: mutate the independent test backend to accept any
   version.
4. **The stop ends it at the first step.** Test: the stop sequence reports that closing stdin ended
   the process. Shown to fail: mutate the independent test backend to keep running at end of input.
5. **It links no library of ventus and uses `serde_json` only through `Value`.** Test: `cargo tree`
   on the package lists `serde_json` and its own dependencies, and no package of the workspace; and
   its source is read at the slice's review for a derive or a type that mirrors a type of ventus.

The acceptance criteria `acceptance@backend-protocol@a1-standard-library-only` and
`acceptance@backend-protocol@a2-reference-document-alone` are judged at this slice, and reported
in the messages of the commits that land it, as
`skill@knowledge-architect-planning@acceptance-criteria` says.

## Fixtures

The independent test backend above, written in the vocabulary of the reference document that slice 4
generates; it needs nothing the vocabulary cannot express, or A2 fires.

## Audit subjects

- The milestone document's acceptance criteria A1 and A2, `criterion@backend-protocol@no-sdk-needed`,
  and the thread `thread@backend-protocol@milestone-scope` with its arguments
  `argument@backend-protocol@arg-124` and `argument@backend-protocol@arg-125`.
- The generated reference document of slice 4, read whole.
- The Cargo reference, section "Environment variables", for `CARGO_BIN_EXE_<name>` and for what
  lets the test find cargo and the target directory.
- `skill@knowledge-architect-component-creation`, since the package is a new crate of the
  workspace: whether it belongs to the Component `protocol`, to another Component, or to none.
- `issue@ventus@testing-architecture`.
- A line is split on the byte 0x0A alone (`design@protocol@transport-framing`): the writer of the
  independent test backend reads its input by that rule, not by a function that also splits on
  U+0085, U+2028 or U+2029, which a JSON string may hold raw, as Python's `str.splitlines` does.
  Found by the specification reading at slice 1's design audit, from Python's documentation, not
  measured.

## Fails alone on

- `acceptance@backend-protocol@a1-standard-library-only` or
  `acceptance@backend-protocol@a2-reference-document-alone` firing.

## Premises that expire

- The test builds a binary of another package with cargo. Where `issue@ventus@testing-architecture`
  gives the workspace a shared way to reach fixture binaries, the test may use it.

## Harvest

At this slice's landing:

- The reports on `acceptance@backend-protocol@a1-standard-library-only` and
  `acceptance@backend-protocol@a2-reference-document-alone`, in the landing commits.
- The satisfaction of `criterion@backend-protocol@no-sdk-needed`, reported beside A1.
- No design head: this slice decides nothing the earlier slices' heads do not hold.

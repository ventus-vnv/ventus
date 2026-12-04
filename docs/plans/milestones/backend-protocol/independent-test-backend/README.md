# Slice 5 of the backend protocol: the independent test backend

The spec of slice 5 of `milestone@plans@backend-protocol`. Read the milestone document whole
before this spec, as `skill@knowledge-architect-planning@working-a-slice` says. The threads,
arguments, decided design and acceptance criteria it cites are items and sections of the milestone
document. This spec is harvested when its slice lands: its directory moves under the
milestone's harvested/ directory, frozen there, and leaves with the milestone.

## Builds

- **The independent test backend**, a Rust program in a package of its own, a member of the
  workspace in `path@ventus@Cargo.toml`. The slice chooses the package's directory and its name,
  and states both here when it chooses. `design@ventus@package-prefix` binds the packages under
  `crates/` only, so whether the name takes the prefix `ventus-` is the slice's choice too. The
  package is never published, so its directory is outside `crates/`, as
  `design@ventus@crates-directory` says. The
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
  `planned@protocol@reference/protocol.md` and
  `planned@protocol@reference/protocol.schema.json`, placed in a directory outside the
  repository, and the documentation of Rust's standard library and of `serde_json`; the agent works
  in that directory and has no access to the repository. The writer reports every fact it needed
  that the document did not state. The implementing session then moves the program into the
  package's directory, unchanged but for the package's manifest.
- **An integration test of the protocol crate** that drives the independent test backend through
  slice 2's supervision, one process per role: the handshake; one request of the role; the stop. The protocol crate
  cannot reach the binary through `CARGO_BIN_EXE_<name>`: the Cargo reference, section
  "Environment variables", sets it for the binary targets built with the integration test, which
  are the package's own, and that binary belongs to another package; the slice's audit confirms this
  reading. The test builds the two binaries with cargo,
  `cargo build -p` with the package's name, and runs them from the target directory; or the slice
  makes another choice, which it states here. Whether a cargo run from inside `cargo test` waits on
  the lock of the outer build's target directory is not established: the slice measures it, and a
  target directory of the test's own avoids sharing that lock. The refusal of a wrong version is tested apart: slice
  2's supervision sends only the crate's version, so that test writes a raw `initialize` with another
  version to the process's stdin directly and reads its answer from its stdout.

Where the independent test backend lives, a fixture of this milestone's tests, may be moved by
`issue@ventus@testing-architecture`.

## Claims

1. **The handshake of each process names the role its binary serves.** Test: the integration test
   starts each of the two binaries of the independent test backend, and each `initialize` gets a
   reply with the backend's name, its version and that binary's one `role`. Shown to fail: mutate
   the independent test backend so that both binaries reply with the same role.
2. **One request of each role is answered with a value of its type.** Test: one request of
   `project/studies` to the project process and one of `executor/start` to the executor process,
   each answer parsed by the Rust types of the protocol crate. Shown to fail: mutate one answer's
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

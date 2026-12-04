---
kind: todo
---
# No shared way yet to test ventus across its parts

## Summary

Decide, for the whole project, how ventus is tested across its parts: beside unit tests, at least fuzz testing of the protocols and servers, and one integrated test suite that holds the shared fixtures, a mock backend among them.

## Details

### What

ventus is made of parts that interact over several kinds of interfaces: a protocol between the core and backends that run as separate processes, a run record on disk that the report reads, and later a server that campaigns report to. The owner stated that such a project needs its testing decided once for all of its parts, taking every part into account, rather than unit tests written in each part along its development, each with its own copies of fixtures, mocks and logic to run things. Beside the unit tests local to each part, the owner expects at least two kinds of testing above them:

- fuzz testing of the protocols and of the servers;
- one integrated test suite that holds the fixtures needed to centralise testing, such as a mock backend, which might be a crate of its own, and whatever else integrated tests need to run.

For its own tests, the owner stated, ventus would need a mock backend with various convenient capabilities to simulate various situations and setups.

The main open design questions:

- where the integrated suite and its fixtures live in the workspace, and whether the mock backend is a crate of its own;
- what the mock backend can simulate, on each axis: for a project, studies whose preparation adds tasks, artifacts present, missing or changed, failures at each step; for computing resources, tasks that hang, die, or outlive ventus, a reboot, a queue; what a test declares to get each one;
- which protocol messages and which server endpoints are fuzzed, against which properties, and with which tool;
- how a test drives ventus: through its public interfaces only, or also inside the core;
- which of these runs in the gates of `design@xtask@one-gates-verdict`, and which runs apart because of its cost.

This item designs a first shape; most of it is built by the items after it, not upfront. On the owner's word: fuzzing applies only to protocols and untrusted boundaries that exist, and should probably wait until a protocol has converged somewhat, so as not to fuzz an unfinished state; and, as the owner thinks, the integrated suite with the mock backend cannot run in full before ventus reaches an end-to-end usable state, though parts of it might be built along the rest of the work. In the session's reading, not the owner's word, that state is first reached at the end of `issue@ventus@campaign-report`, which states that its end is the first state of ventus usable end to end. Each later item builds the part of the testing its own work needs, reopens the shapes of this design that its own design meets, and may change them (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: its mock backend, `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/mock/`, which follows the real backend's contracts wherever the core can observe them, and its demonstration trees in `demo.py` there; section 11 of its design document and `#trust-integration`, on tests that run the real program instead of a stand-in.

It depends on `register@protocol@design`, since the mock backend speaks that protocol.

### Why it matters

Without it, each later item writes its own fixtures, mocks and runner logic, and the copies drift apart. The tests that show several goals met need a setup that no single part holds: a stop that reaches running and queued tasks (`goal@complete-stop`), a resume after a crash or a reboot (`goal@resumable-campaigns`), a campaign that outlives the session that started it (`goal@unattended-campaigns`), and backends in any language exchanging messages with ventus (`goal@easy-adaptation`). It bears on `design@xtask@one-gates-verdict`, which lists the tests among the gates.

### What would close it

On the owner's word, this item is discussed here and implemented as part of the milestones that follow it, each reopening the shapes it meets when it is designed. So this entry closes when a plan document records the design session's outcome and schedules the first part of the testing work, and each other part is written into the entry of the later item that builds it, as a lead its own design session takes up again, not as a decided design. Adding that plan document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

### Leads from the design of the backend protocol

- A test that drives ventus through its command line finds a manifest by searching up to the
  filesystem root, so a stray `ventus.toml` in an ancestor of the test's directory would be used;
  tests isolate themselves with `--manifest` once the reader exists. Source: the second record
  search of the milestone of the backend protocol, its verdict on this entry;
  `design@ventus@manifest-search`.
- The milestone of the backend protocol built two fixtures of its own tests, the test backend of
  its supervision slice and the independent test backend, a Rust program that links no crate of
  ventus. This item may move the first into the shared suite. The second is bounded by
  `design@protocol@reference-shown-sufficient`: it is not edited, it is not kept as a second
  implementation for differential tests, and it is removed when the protocol version moves.
  Source: that milestone's section "Later consequences", and that head.
- Situations the investigations found that a mock backend would simulate to test the later items: a
  task's exit code lost after a reattach, which PSI/J's local executor reports as 0
  (`path@ventus@docs/grounding/psij.md`); a task started twice by its scheduler (DRMAA2 `REQUEUED`,
  `path@ventus@docs/grounding/drmaa2.md`); a backend that writes a line to stdout that is no
  protocol message, premortem cause 5 of the design of the backend protocol; an executor whose
  scheduler accepts no work for a time, the earlier tool's `#sserver-watch`
  (`path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 555 on `next`); a study whose task
  failed and whose artifacts are asked anyway, some "not produced"
  (`design@protocol@not-produced-declared`); attachments, one declared with an error
  (`design@protocol@study-attachments`). A comparison is no backend's
  (`design@ventus@comparators-in-core`), so no mock backend simulates a comparator: a comparison
  given one side (`design@ventus@one-sided-check`) is a test of ventus's own comparators, which
  `issue@ventus@checks-and-references` designs. This extends the entry's question of what the mock
  backend simulates on each axis, a project backend and an executor backend, each process holding
  one role (`design@protocol@one-role-per-backend-process`).
- `design@ventus@crates-directory` places a package that serves only the project's tests outside
  `crates/`, which bounds part of this entry's question of where the integrated suite and its
  fixtures live and whether the mock backend is a crate of its own: such a package, the mock
  backend's included, lives outside `crates/`. Source: the review before the merge of the branch
  that built slice 1, the framing and the handshake, of the milestone of the backend protocol.
- No test runs the stop of a backend on Windows: the continuous integration runs on Linux alone, and
  the tests of the stop that end at its later steps run on Unix only, so step 5 on Windows,
  `TerminateProcess`, is reached by no test (`design@protocol@stop-sequence`). Premortem cause 6 of
  the design of the backend protocol, the stop not working on Windows, is therefore silent; a check
  computes it, a Windows host running the stop's tests, with a test that ends a backend at step 5
  there. This item decides which tests run in the gates and on which hosts. Source: the review
  before the merge of slice 2, the supervision, of the milestone of the backend protocol.

### Leads from the independent test backend

- The independent test backend, the fixture of slice 5 of the milestone of the backend protocol,
  is the package `ventus-independent-test-backend` at
  `path@ventus@tools/independent-test-backend/`, which belongs to no Component: a binary target in
  `path@ventus@crates/protocol/` would carry that package's dependencies, which the fixture must
  not have, and as a Component of its own it takes no decision. This item neither edits it nor
  keeps it as a second implementation for differential tests: it is removed when the protocol
  version moves (`design@protocol@reference-shown-sufficient`).
- A test reaches a binary of another package by building it: Cargo sets `CARGO_BIN_EXE_<name>` only
  for the binary targets of the package under test, which a probe of `option_env!` in a test of the
  protocol crate confirmed. `path@protocol@tests/independent_backend.rs` builds the fixture's two
  binaries once per run of its file, with the cargo that builds it, `env!("CARGO")`, into a
  directory under `CARGO_TARGET_TMPDIR`, which lies inside whatever target directory the outer cargo
  uses. With cargo 1.99.1 on the owner's Linux machine, such a build into the workspace's `target/`,
  from inside `cargo test`, did not wait on the outer build's lock. A shared way to reach fixture
  binaries would replace that function.
- That build sits in a test file of its own, since cargo runs one test binary at a time and a build
  beside the timing-bound tests of `path@protocol@tests/supervision.rs` loads the machine they
  measure (`issue@protocol@restart-test-intermittent`). Source: the design audit of slice 5 of the
  milestone of the backend protocol, in the message of the commit "Apply the design audit of slice
  5 of the backend protocol in place".

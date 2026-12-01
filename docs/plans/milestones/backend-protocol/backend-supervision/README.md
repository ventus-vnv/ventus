# Slice 2 of the backend protocol: supervision of a backend

The spec of slice 2 of `milestone@plans@backend-protocol`. Read the milestone document whole
before this spec, as `skill@knowledge-architect-planning@working-a-slice` says. The threads,
arguments and decided design it cites are items and sections of the milestone document. This spec
is harvested when its slice lands: its directory moves under the milestone's harvested/
directory, frozen there, and leaves with the milestone.

## Builds

The core's side of the protocol, in the protocol crate
(`thread@backend-protocol@backend-lifecycle`, `thread@backend-protocol@stateless-backends`):

- **Spawning** a backend from an argv with a working directory, its stdin and stdout piped for
  the protocol and its stderr piped for the log. The backend inherits ventus's environment
  (`thread@backend-protocol@backend-environment`).
- **The handshake** under a start timeout: ventus sends `initialize` with the crate's protocol
  version and reads the reply, or the refusal of slice 1, before the timeout ends.
- **At most one request in flight per process**
  (`thread@backend-protocol@one-request-at-a-time`): the call that sends a request returns its
  answer, and takes the supervised process exclusively while it runs.
- **stderr captured line by line** into a log file the caller names.
- **The stop sequence** of the milestone document's second mapping table, on Unix and on Windows.
  The two waits are durations this slice chooses and states in a comment at the code, with their
  basis. Step 3 sends SIGTERM from the crate's own code, which the standard library cannot do:
  `std::process::Child::kill` sends SIGKILL on Unix, and the call that sends another signal is
  unstable. The slice adds a dependency for it, its choice, such as `libc` or `nix`, names it here
  when it chooses, and commits the matching change of `path@ventus@Cargo.lock`. The same dependency
  serves the test backend's mode that ignores SIGTERM.
- **A bounded restart** of a crashed backend: its request in flight fails, and a new instance is
  started and handshaken for the next request, up to a bound on crashes this slice chooses and
  states, with its basis; past the bound, the supervision reports the backend as failed. The prior
  art the discussion read, a start timeout of 1 minute by default and a stop after 5 crashes in 180
  seconds (`argument@backend-protocol@arg-39`), is the basis offered.
- **An error naming the backend and quoting the offending line** when its stdout carries a line
  that is not a protocol message (premortem cause 5).

The manifest's reader is not built here (`thread@backend-protocol@project-manifest`): it is built
with ventus's first command line, in `issue@ventus@graph-engine-and-local-executor`. The tests pass
an argv directly.

## Claims

Each claim's test drives the test backend, a real process, and is shown to fail against a wrong
implementation with `cargo x mutate`.

1. **A started backend is handshaken.** Spawned from an argv in a working directory, the test
   backend receives `initialize` and its reply's name, version and roles reach the caller; it ran
   in the directory given. Test: the test backend writes its working directory on its stderr, and
   the test reads it from the captured log file; the reply carries no field for it. Shown to fail:
   mutate the spawn to ignore the working directory.
2. **A start that does not answer in time fails, and leaves no process.** A backend that never
   answers `initialize` is reported as a start timeout naming it, and its process has ended when the
   call returns. Test: the test backend in its silent mode. Shown to fail: mutate the timeout
   path to return without stopping the process.
3. **A refused version reaches the caller with both versions.** Test: the test backend told to
   refuse the version; the error names the backend and carries `supported` and `requested`. Shown
   to fail: mutate the supervision to map the refusal to a generic error.
4. **One request in flight.** The supervision writes a request only after it has read the answer to
   the previous one. Test: the test backend, in its checking mode, reads stdin on a thread of its
   own and, after reading a request, waits a short time before answering; it answers with an error
   if a second request arrived meanwhile. A run of several requests gets no such error. Shown to
   fail: mutate the supervision to write the next request before reading the answer.
5. **stderr reaches the log file, line by line, in order.** Test: the test backend writes known
   lines to stderr, interleaved with answers; the log file holds them in order and complete after the
   stop. Shown to fail: mutate the capture to keep only the last line.
6. **The stop ends the process at the first step that works.** A backend that exits at end of
   input ends at step 1; one that ignores the end of its input ends at step 3 on Unix; one that also
   ignores SIGTERM ends at step 5. The call reports which step ended it. Tests: three modes of the
   test backend, on Unix. Shown to fail: mutate the sequence to skip the wait after closing stdin,
   so that a well-behaved backend is reported ended by a later step.
7. **A crashed backend is restarted, up to the bound.** Its request in flight fails with an error
   naming it; the next request is served by a new instance; past the bound, the supervision reports
   the backend failed and starts no other. Test: the test backend told to crash on its nth
   request. Shown to fail: mutate the bound check off by one.
8. **A line on stdout that is not a message is reported naming the backend and quoting the line**
   (premortem cause 5, `thread@backend-protocol@transport-framing`). Test: the test backend in
   its garbage mode prints a line of text before its answer; the error holds the backend's name
   and the line verbatim. Shown to fail: mutate the error to drop the line.

The Windows steps of the stop sequence have no test in the gates, which run on Linux
(`path@ventus@.github/workflows/ci.yml` runs `ubuntu-latest`): the slice states this in its commit,
and the Windows code is reviewed against the second mapping table.

## Fixtures

The test backend, a binary target of the protocol crate, `test-backend`, in
`planned@protocol@src/bin/test-backend.rs`. In every mode but the checking mode of claim 4,
it serves the protocol through slice 1's serving loop; the checking mode reads stdin on a thread of
its own and answers each line itself, since the serving loop reads the next line only after it has
answered the last. It holds no role, and takes its mode from its argv: a normal mode; a silent mode
that never answers `initialize`; a mode that refuses the version; a mode that crashes on its nth
request; a mode that ignores the end of its input; a mode that also ignores SIGTERM; a mode that
prints a line that is not a message; a mode that writes known lines to stderr; the checking mode of
claim 4; and a mode that writes its working directory on its stderr. The tests find it through
`CARGO_BIN_EXE_test-backend`, which Cargo sets for integration tests. Ignoring SIGTERM needs a
signal call the standard library does not offer; it uses the dependency that "Builds" adds for the
stop sequence. Where `issue@ventus@testing-architecture` later puts the shared fixtures, it may move
this one.

## Audit subjects

- The milestone document's "Decided design", subsections "Lifecycle of a backend process",
  "Statelessness" and "One request at a time"; the second table of "Mapping tables"; premortem
  causes 5 and 6.
- `issue@ventus@goal-reuse-across-projects`, the owner's word that Windows is not out of scope.
- `issue@ventus@graph-engine-and-local-executor`, which owns the manifest's reader and the local
  executor's process control.
- `issue@ventus@testing-architecture`, which owns the shared mock backend.
- The Rust standard library's `std::process::Child`: what `kill` sends on each platform, and how
  closing a child's stdin is done; and the signal crate the slice chooses.
- What slice 1 built for the core's side, found by its review: the module `message` of
  `path@protocol@src/message.rs` serves the backend's direction only, `Request` read from a JSON
  value and `Response` written, so the core's side writes requests and reads responses with types
  this slice adds or extends; the removal of a line's ending is private to the serving loop, in
  `path@protocol@src/serve.rs`, while the core reads the backend's stdout by the same rule; and the
  JSON library refuses to read a value nested 128 levels deep or more, while a backend may write a
  result at any depth (`design@protocol@points-left-open`).
- Prior art for the wait between SIGTERM and SIGKILL: the earlier tool waits 10 seconds,
  `TERMINATE_GRACE_S = 10.0`, before it sends SIGKILL to a study's process group
  (`path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`, lines 55 and 56, and its
  `terminate`, lines 320 to 329, on `next`); found by the comparison with the earlier tool at slice
  1's design audit.

## Fails alone on

- A process of the test backend left running after a stop or a failed start.
- A misbehaviour of the test backend, a crash, a hang, a refusal or a line that is not a message,
  not reported as its claim says.

## Premises that expire

- The tests pass an argv directly. When the graph-engine item builds the manifest's reader, the argv
  comes from the manifest; the milestone document's harvest row records
  `thread@backend-protocol@project-manifest` as a head of the root design home, which that item's
  issue entry cites.
- The test backend is a fixture of this crate until `issue@ventus@testing-architecture` decides
  where shared fixtures live.

## Harvest

At this slice's landing, under `skill@knowledge-architect-decision-recording`:

- **The design home of the Component `protocol`**: a head for
  `thread@backend-protocol@backend-lifecycle`, with the stop sequence per platform, the start
  timeout and the bounded restart, which cites `design@protocol@long-lived-backend` for the exit of
  a backend at the end of its input rather than stating it again; `thread@backend-protocol@stateless-backends`, as far as
  the restart relies on it, the head that `design@protocol@one-request-at-a-time` then cites for
  the premise it states in words, that a kill loses only the request in flight; and the part of `thread@backend-protocol@backend-environment` this
  slice builds: the supervision spawns a backend with ventus's environment.
- **The root design home**: `design@ventus@protocol-crate` is extended with the core's side that
  the crate then holds, the supervision the core runs, and with its users, the core, the local
  executor, the shared mock backend and the backend-testing tool, as
  `thread@backend-protocol@protocol-crate` decides.
- **The losing alternatives of these threads**, from the milestone document's "Losing
  alternatives", judged under `skill@knowledge-architect-decision-recording@losing-alternatives`
  and written into the Component's `rejected` home, with the heads that cite them, in the same
  change.
- Premortem cause 5 is reported as this slice's claim 8, with its test.

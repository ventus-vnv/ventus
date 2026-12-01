# Slice 2 of the adaptation protocol: supervision of an adaptation

The spec of slice 2 of `milestone@plans@adaptation-protocol`. Read the milestone document whole
before this spec, as `skill@knowledge-architect-planning@working-a-slice` says. The threads,
arguments and decided design it cites are items and sections of the milestone document. This spec
leaves when its slice lands.

## Builds

The core's side of the protocol, in the protocol crate
(`thread@adaptation-protocol@adaptation-lifecycle`, `thread@adaptation-protocol@stateless-adaptations`):

- **Spawning** an adaptation from an argv with a working directory, its stdin and stdout piped for
  the protocol and its stderr piped for the log.
- **The handshake** under a start timeout: ventus sends `initialize` with the crate's protocol
  version and reads the reply, or the refusal of slice 1, before the timeout ends.
- **At most one request in flight per process**
  (`thread@adaptation-protocol@one-request-at-a-time`): the call that sends a request returns its
  answer, and takes the supervised process exclusively while it runs.
- **stderr captured line by line** into a log file the caller names.
- **The stop sequence** of the milestone document's second mapping table, on Unix and on Windows.
  The two waits are durations this slice chooses and states in a comment at the code, with their
  basis. Step 3 sends SIGTERM from the crate's own code, which the standard library cannot do:
  `std::process::Child::kill` sends SIGKILL on Unix, and the call that sends another signal is
  unstable. The slice adds a dependency for it, its choice, such as `libc` or `nix`, names it here
  when it chooses, and commits the matching change of `path@ventus@Cargo.lock`. The same dependency
  serves the test adaptation's mode that ignores SIGTERM.
- **A bounded restart** of a crashed adaptation: its request in flight fails, and a new instance is
  started and handshaken for the next request, up to a bound on crashes this slice chooses and
  states, with its basis; past the bound, the supervision reports the adaptation as failed. The prior
  art the discussion read, a start timeout of 1 minute by default and a stop after 5 crashes in 180
  seconds (`argument@adaptation-protocol@arg-39`), is the basis offered.
- **An error naming the adaptation and quoting the offending line** when its stdout carries a line
  that is not a protocol message (premortem cause 5).

The manifest's reader is not built here (`thread@adaptation-protocol@project-manifest`): it is built
with ventus's first command line, in `issue@ventus@graph-engine-and-local-executor`. The tests pass
an argv directly.

## Claims

Each claim's test drives the test adaptation, a real process, and is shown to fail against a wrong
implementation with `cargo x mutate`.

1. **A started adaptation is handshaken.** Spawned from an argv in a working directory, the test
   adaptation receives `initialize` and its reply's name, version and roles reach the caller; it ran
   in the directory given. Test: the test adaptation writes its working directory on its stderr, and
   the test reads it from the captured log file; the reply carries no field for it. Shown to fail:
   mutate the spawn to ignore the working directory.
2. **A start that does not answer in time fails, and leaves no process.** An adaptation that never
   answers `initialize` is reported as a start timeout naming it, and its process has ended when the
   call returns. Test: the test adaptation in its silent mode. Shown to fail: mutate the timeout
   path to return without stopping the process.
3. **A refused version reaches the caller with both versions.** Test: the test adaptation told to
   refuse the version; the error names the adaptation and carries `supported` and `requested`. Shown
   to fail: mutate the supervision to map the refusal to a generic error.
4. **One request in flight.** The supervision writes a request only after it has read the answer to
   the previous one. Test: the test adaptation, in its checking mode, reads stdin on a thread of its
   own and, after reading a request, waits a short time before answering; it answers with an error
   if a second request arrived meanwhile. A run of several requests gets no such error. Shown to
   fail: mutate the supervision to write the next request before reading the answer.
5. **stderr reaches the log file, line by line, in order.** Test: the test adaptation writes known
   lines to stderr, interleaved with answers; the log file holds them in order and complete after the
   stop. Shown to fail: mutate the capture to keep only the last line.
6. **The stop ends the process at the first step that works.** An adaptation that exits at end of
   input ends at step 1; one that ignores the end of its input ends at step 3 on Unix; one that also
   ignores SIGTERM ends at step 5. The call reports which step ended it. Tests: three modes of the
   test adaptation, on Unix. Shown to fail: mutate the sequence to skip the wait after closing stdin,
   so that a well-behaved adaptation is reported ended by a later step.
7. **A crashed adaptation is restarted, up to the bound.** Its request in flight fails with an error
   naming it; the next request is served by a new instance; past the bound, the supervision reports
   the adaptation failed and starts no other. Test: the test adaptation told to crash on its nth
   request. Shown to fail: mutate the bound check off by one.
8. **A line on stdout that is not a message is reported naming the adaptation and quoting the line**
   (premortem cause 5, `thread@adaptation-protocol@transport-framing`). Test: the test adaptation in
   its garbage mode prints a line of text before its answer; the error holds the adaptation's name
   and the line verbatim. Shown to fail: mutate the error to drop the line.

The Windows steps of the stop sequence have no test in the gates, which run on Linux
(`path@ventus@.github/workflows/ci.yml` runs `ubuntu-latest`): the slice states this in its commit,
and the Windows code is reviewed against the second mapping table.

## Fixtures

The test adaptation, a binary target of the protocol crate, `test-adaptation`, in
`planned@ventus@protocol/src/bin/test-adaptation.rs`. It serves the protocol through slice 1's
serving loop, holds no role, and takes its mode from its argv: a normal mode; a silent mode that
never answers `initialize`; a mode that refuses the version; a mode that crashes on its nth request;
a mode that ignores the end of its input; a mode that also ignores SIGTERM; a mode that prints a line
that is not a message; a mode that writes known lines to stderr; the checking mode of claim 4; and a
mode that writes its working directory on its stderr. The tests find it through
`CARGO_BIN_EXE_test-adaptation`, which Cargo sets for integration tests. Ignoring SIGTERM needs a
signal call the standard library does not offer; it uses the dependency that "Builds" adds for the
stop sequence. Where `issue@ventus@testing-architecture`
later puts the shared fixtures, it may move this one.

## Audit subjects

- The milestone document's "Decided design", subsections "Lifecycle of an adaptation process",
  "Statelessness" and "One request at a time"; the second table of "Mapping tables"; premortem
  causes 5 and 6.
- `issue@ventus@goal-reuse-across-projects`, the owner's word that Windows is not out of scope.
- `issue@ventus@graph-engine-and-local-executor`, which owns the manifest's reader and the local
  executor's process control.
- `issue@ventus@testing-architecture`, which owns the shared mock adaptation.
- The Rust standard library's `std::process::Child`: what `kill` sends on each platform, and how
  closing a child's stdin is done; and the signal crate the slice chooses.

## Fails alone on

- A process of the test adaptation left running after a stop or a failed start.
- A misbehaviour of the test adaptation, a crash, a hang, a refusal or a line that is not a message,
  not reported as its claim says.

## Premises that expire

- The tests pass an argv directly. When the graph-engine item builds the manifest's reader, the argv
  comes from the manifest; the README harvest row of the milestone document writes
  `thread@adaptation-protocol@project-manifest` into that item's issue entry, which watches it.
- The test adaptation is a fixture of this crate until `issue@ventus@testing-architecture` decides
  where shared fixtures live.

## Harvest

At this slice's landing, under `skill@knowledge-architect-decision-recording`:

- **The design home of the Component `protocol`**: a head for
  `thread@adaptation-protocol@adaptation-lifecycle`, with the stop sequence per platform, the start
  timeout and the bounded restart; and `thread@adaptation-protocol@stateless-adaptations`, as far as
  the restart relies on it.
- **The losing alternatives of these threads**, from the milestone document's "Losing
  alternatives", judged under `skill@knowledge-architect-decision-recording@losing-alternatives`
  and written into the Component's `rejected` home, with the heads that cite them, in the same
  change.
- Premortem cause 5 is reported as this slice's claim 8, with its test.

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
  (`thread@backend-protocol@backend-environment`). The caller gives the backend a name, which every
  error of the supervision carries: a start timeout names the backend before any reply has given
  its own name.
- **The handshake** under a start timeout: ventus sends `initialize` with the crate's protocol
  version, its params an object of named fields (`design@protocol@initialize-params-by-name`), and
  reads the reply, or the refusal of slice 1, before the timeout ends. The reply's name, version,
  roles and capabilities reach the caller unchanged; after a restart, the caller reads the reply of
  the instance now running, never the first one's.
- **At most one request in flight per process**
  (`thread@backend-protocol@one-request-at-a-time`): the call that sends a request returns its
  answer, and takes the supervised process exclusively while it runs. Each request is one JSON-RPC
  2.0 request object on one line, `jsonrpc` "2.0", an integer `id`, and `params` an object or
  absent, never null (`design@protocol@request-envelope`); no batch is sent. No timeout bounds the
  answer to a request other than `initialize`: how long ventus waits for each answer is
  `issue@ventus@graph-engine-and-local-executor`'s.
- **What the core does with each line of the backend's stdout** while a request is in flight. An
  empty line is skipped, as the serving loop skips one (`design@protocol@empty-line-skipped`). A
  response object whose `id` is the request's is the answer: a result reaches the caller, and an
  error reaches it with its code, its `message` and its data, so that every refusal of the first
  mapping table, -32001 with `supported` and `requested` included, tells the caller which condition
  failed and why (`design@protocol@error-codes`); a refusal of the version reaches it with its two
  versions alone, the other members of its error not. An error response whose `id` is null is the
  answer too: JSON-RPC 2.0, section 5, has a server answer with a null `id` a request whose `id` it
  could not read, and one request alone is in flight; a null `id` with a result is no answer.
  Members of a response beyond `jsonrpc`, `id`, `result` and `error` are not judged, as the serving
  loop judges none beyond a request's (`design@protocol@response-members-not-judged`); a JSON
  object that holds a string `method` is a request or a notification, below, whatever its other
  members. Any other line is claim 8's
  error, naming the backend, quoting the line and saying why it is not the answer: a line that is
  not valid UTF-8 or not one JSON value, a line the JSON library refuses at one of its limits, such
  as a result nested 128 levels deep or more (`design@protocol@points-left-open`), whose reason says
  so, an object holding a string `method`, a request or a notification from the backend, which
  `design@protocol@one-request-at-a-time` says a backend never sends, a value that is no JSON-RPC
  2.0 response, and a response with another `id`. The request in flight fails with it,
  and the instance is stopped by the stop sequence, since a stream that carries one line that is no
  message cannot be trusted for the next (`design@protocol@stdout-protocol-only`). A line the
  backend wrote while no request was in flight, once read, is judged before the next request is
  written: an empty line is skipped, and any other is claim 8's error for that request, which is not
  written; one still in the pipe when the request is written is judged after it. A
  crash is seen when the backend's process ends as well as when its stdout ends, since a process the
  backend started can hold that stdout open: the lines already written are read for a bounded time,
  then the request fails as a crash, during the handshake as well, even where that read ends after
  the start timeout. The request is written to the backend's stdin from a thread of its own, so that
  a write a held stdin blocks does not keep the process's end from being seen.
- **stderr captured line by line** into a log file the caller names, opened for appending, so that
  the lines of every instance of one backend, its restarts included, are kept in order, each as the
  backend wrote it; the supervision parses no line, since what the record keeps of a log is
  `issue@ventus@run-record-and-provenance`'s.
- **The stop sequence** of the milestone document's second mapping table, on Unix and on Windows.
  The two waits are durations this slice chooses and states in a comment at the code, with their
  basis, and the caller may set them, so that a test of the last step does not wait for the
  defaults. Step 1 drops the backend's stdin. Steps 3 and 5 signal the backend's process alone,
  never its process group, since the death of an executor backend leaves its tasks running
  ("Lifecycle of a backend process") and a task in the backend's group would end with it, where
  `goal@resumable-campaigns` keeps it for a resume; the earlier tool signals a study's group, a
  study being the process tree it runs. Step 3 sends SIGTERM from the crate's own code, which the
  standard library cannot do: `std::process::Child::kill` sends SIGKILL on Unix, and the call that
  sends another signal is unstable. The dependency is `nix`, with its feature `signal`, on Unix
  only: the crate forbids unsafe code (`unsafe_code = "forbid"` in `path@protocol@Cargo.toml`),
  every call of `libc` is unsafe, and `nix::sys::signal::kill` is a safe function. The change of
  `path@ventus@Cargo.lock` is committed with it. Step 5 is `std::process::Child::kill`, SIGKILL on
  Unix and `TerminateProcess` on Windows.
- **A bounded restart** of a backend whose instance failed: its request in flight fails, and a new
  instance is started and handshaken for the next request, up to a bound this slice states, with its
  basis; past the bound, the supervision reports the backend as failed, and starts no other. An
  instance fails when it crashes, its stdout ending or its stdin refusing a write while a request is
  in flight, and when the supervision stops it for a line that is no answer: a backend that wrote
  such a line on every request would otherwise be restarted without end, which the bound exists to
  prevent. A start that fails counts as a failure too, whatever its cause, since a backend that
  never answers would otherwise be started again on every request. The bound counts failures
  within a window of time, not in total, so that a backend that fails now and then over a campaign
  of days is restarted without the user, as `goal@unattended-campaigns` asks; a bound on the total
  would end such a campaign. Its default is the prior art the discussion read, 5 failures in 180
  seconds (`argument@backend-protocol@arg-39`), and the start timeout's is 1 minute, from the same
  argument; the caller may set both.
- **An error naming the backend and quoting the offending line** when its stdout carries a line
  that is not a protocol message (premortem cause 5).

The code is a module of its own in the protocol crate, `supervision`, the one owner of the backend
process, an external effect; its tests are a test file of their own,
`path@protocol@tests/supervision.rs`, since the module doc of `path@protocol@tests/serve.rs`
limits that file to the serving loop. The rule by which a line's ending is removed, private to the
serving loop in `path@protocol@src/serve.rs` (the function `strip_ending`), is read by the
supervision too: it moves into `path@protocol@src/message.rs`, beside `write_message`, the writing
side of the same framing, in a commit of its own before the supervision is written.

The manifest's reader is not built here (`thread@backend-protocol@project-manifest`): it is built
with ventus's first command line, in `issue@ventus@graph-engine-and-local-executor`. The tests pass
an argv directly.

## Claims

Each claim's test drives the test backend, a real process, and is shown to fail against a wrong
implementation with `cargo x mutate`.

1. **A started backend is handshaken.** Spawned from an argv in a working directory, the test
   backend receives `initialize` and its reply's name, version and roles reach the caller; it ran
   in the directory given. The test backend's reply declares roles, so that a supervision that
   dropped them would fail the test. Test: the test backend writes its working directory on its stderr, and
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
   request, with a bound the test sets. Shown to fail: mutate the bound check off by one.
8. **A line on stdout that is not a message is reported naming the backend and quoting the line**
   (premortem cause 5, `thread@backend-protocol@transport-framing`). Test: the test backend in
   its normal mode answers its method `garbage` by printing a line of text before its answer; the error holds the backend's name
   and the line verbatim, and the next request is served by a new instance. Shown to fail: mutate
   the error to drop the line.

The work added claims 9 to 27 and further unit claims to these eight, each with its test and its
recorded mutation in the message of the commit that added it, the test naming its claim: every failed
start counts toward the bound; the stop returns while a process the backend started holds its stderr;
a dropped supervision stops its process; failures spaced past the window do not fail the backend; a
process that fails during a request is stopped; the stderr written at the end of input is in the
log after the stop; an error answer reaches the caller with its data and counts nothing; an invalid
reply to `initialize` fails the start; request ids are distinct; a crash is seen while a process the
backend started holds its stdout; the handshake is bounded under a flood of empty lines; a line
written between two requests fails the next one, unwritten; a duration too large bounds nothing; a
crash is seen while a process the backend started holds its stdin and a write is pending; a crash
before the start timeout wins over it; a queued empty line is skipped; the end of stdout while the
process runs is a crash; an answer written within the drain after the process's end is read; and
errors opening the log or spawning the program count toward the bound.

The Windows steps of the stop sequence have no test in the gates, which run on Linux
(`path@ventus@.github/workflows/ci.yml` runs `ubuntu-latest`): the slice states this in its commit,
and the Windows code is reviewed against the second mapping table.

## Fixtures

The test backend, a binary target of the protocol crate, `test-backend`, in
`path@protocol@src/bin/test-backend.rs`. The modes that serve the protocol do so through slice 1's
serving loop. Six modes do not use it: the checking mode of claim 4 reads stdin on a thread of its
own and answers each line itself, since the serving loop reads the next line only after it has
answered the last; the mode that refuses the version, and the mode that answers `initialize` with a
reply that is none, answer each request themselves, since the serving loop refuses only a version
other than the crate's, which the test backend shares with the supervision; and the silent mode, the
mode that sleeps and the mode that writes empty lines without end answer nothing. It serves no
message of a role, though its reply to `initialize` declares roles, for claim 1; it takes its mode
from its argv: a normal mode; a silent mode that never answers `initialize`; a mode that refuses the
version; a mode that answers `initialize` with a reply that is none; a mode that crashes on its nth
request; a mode that ignores the end of its input; a mode that also ignores SIGTERM; the checking
mode of claim 4, which also refuses an `id` used twice; a mode that writes its working directory on
its stderr; a mode, `holder`, that starts a child holding its stderr, and a mode, `stdout-holder`,
that starts one holding its stdout, the child being the test backend in a mode, `sleep`, that sleeps
30 seconds; a mode that writes lines on its stderr at the end of its input; and a mode, `flood`,
that writes empty lines on its stdout without end. Every mode that runs the serving loop answers the
methods `garbage`, which prints a line that is not a message before its answer, `log`, which writes
known lines to stderr, `fail`, which answers an error with data, and `stray-after`, which writes a
line that is not a message after its answer, besides `echo` and `pid`. The tests find it through
`CARGO_BIN_EXE_test-backend`, which Cargo sets for integration tests. Ignoring SIGTERM needs a
signal call the standard library does not offer; it uses the dependency that "Builds" adds for the
stop sequence, `nix`, whose functions that install a signal handler, `signal` and `sigaction`, are
unsafe, which the crate forbids: the mode blocks SIGTERM instead, with the safe
`nix::sys::signal::SigSet::thread_block`, on its one thread before it reads anything, so that
SIGTERM stays pending and never ends it. The binary target is no package of its own, so
`design@ventus@crates-directory`, whose rule places a package that serves only tests outside
`crates/`, does not move it. Where `issue@ventus@testing-architecture` later puts the shared
fixtures, it may move this one.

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

## What is already decided

The heads this slice's harvest touches, from the heads that cite the decisions the harvest records
and a search of the design homes for the supervision, stderr, the restart and the stop:
`design@ventus@protocol-crate`, which the harvest extends; `design@protocol@one-request-at-a-time`,
which then cites the head of statelessness; and `design@protocol@stdout-protocol-only`, whose
sentence on the capture of standard error cited #backend-lifecycle of this milestone. The design
audit's design-record auditor found each non-conformant as it stood at the audit, so a step brought
each to the rules before the harvest:

- `design@protocol@stdout-protocol-only` held two decisions, standard output for messages only and
  the logs on standard error, each with a rival of its own: the second becomes a head of its own,
  `design@protocol@logs-on-stderr`, which names `goal@easy-adaptation`, the goal its argument already reads as
  `design@protocol@transport-framing` reads it; the reference to the logs in
  `path@protocol@src/serve.rs` follows it.
- `design@protocol@one-request-at-a-time` held a second decision, that the serving loop neither
  answers a notification nor passes one to the backend, with rivals and a reading of JSON-RPC 2.0
  section 4.1 of its own: it becomes a head of its own, `design@protocol@notification-not-served`, which row 4 of
  `design@protocol@error-codes` then cites; and the clause on what `serve` does when an answer
  cannot be written, a choice of that function with no argument in the head, leaves the head, since
  the doc comment of `serve` states it.
- `design@ventus@protocol-crate` argued the Component's existence without reasoning over each
  default criterion of a Component and the signals against a split, as
  `skill@knowledge-architect-decision-recording@head-shape` asks. The argument it lacks is written
  under `skill@knowledge-architect-design`, its in-change path, since it adds an argument, and it
  reasons over the core's side that this slice adds to the crate: the code-split scout of the audit
  reported that side as a second reason to change of the Component, which
  `thread@backend-protocol@protocol-crate` decided against by putting the supervision in the crate.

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
- **Premortem causes 6 and 2** are judged as
  `skill@knowledge-architect-decision-recording@ruled-tripwires` says, against the heads this
  harvest records, as the milestone document's harvest row asks of a cause at the harvest that
  records the head it stresses: cause 6, the stop does not work on Windows, against the head of
  `thread@backend-protocol@backend-lifecycle`; cause 2, statelessness too costly for a large
  project, against the head of `thread@backend-protocol@stateless-backends`. A cause not admitted
  stays a lead in `issue@ventus@graph-engine-and-local-executor`, where it already is.

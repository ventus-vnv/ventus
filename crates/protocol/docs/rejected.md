# Rejected designs

The designs protocol did not keep, and why.

### LSP's `Content-Length` header framing `##content-length-framing`

`live`. Every backend author writes a parser of the header, where a line needs only the language's
standard library. Its one advantage, the existing LSP libraries, brings LSP's own types with them,
so all ventus would reuse is the framing. It would change the framing of every message.

### gRPC, as go-plugin uses `##grpc-transport`

`live`. It needs code generation in every language, so a backend could not be written with only
its language's standard library and a JSON library. It would change the transport and the encoding
of every message.

### One backend process per call `##process-per-call`

`live`. A process started for one request repeats its start and its `initialize` handshake, the
check of its version included, for every request, among them the requests that poll an executor
backend for the state of its tasks, about once a second for a local executor. That this cost
matters is the session's argument, an assumption: it is not measured. It would change how ventus
starts and talks to a backend.

### JSON-RPC 2.0 batches, answered by an array of responses `##jsonrpc-batches`

`live`. MCP removed JSON-RPC batching from its protocol (`path@ventus@docs/grounding/mcp.md`), ventus
sends no batch, and with one request in flight a batch carries no work that a message's params
cannot carry. Accepting batches would ask every backend author to answer an array.

### Capability flags in place of a protocol version, as DAP and LSP chose `##version-flags`

`live`. DAP and LSP chose flags so that older clients keep working
(`path@ventus@docs/grounding/dap.md`, `path@ventus@docs/grounding/lsp.md`), which is the goal
`design@ventus@no-compatibility-before-release` rejects before the first release. It would change
the `initialize` exchange.

### Several roles held by one backend process, declared as a list `##several-roles-per-process`

`live`. Its one argument was a project that ships its own comparisons beside its project backend, in
one program holding both roles, and a project brings no comparator
(`design@ventus@builtin-comparators-only`); of the two roles left, no case was found of one process
that serves both a project and computing resources. It would change the reply to `initialize`.

### Concurrent requests, with LSP's cancellation and notifications `##concurrent-requests`

`live`. Every backend author would write concurrent code: a cancellation or a progress message
requires a backend to read its input while it works on a request
(`path@ventus@docs/grounding/lsp.md`, `path@ventus@docs/grounding/dap.md`). It would add messages
to the protocol and change when a backend reads its input.

### -32600 for a second `initialize` `##second-initialize-invalid-request`

`live`. JSON-RPC 2.0, section 5.1, defines -32600 as "The JSON sent is not a valid Request object.",
and a second `initialize` is a valid Request object, so the code would answer it in a meaning the
specification does not give. It would change the code a backend answers.

### Params of a message given by position `##initialize-params-by-position`

`live`. The meaning of an array would change with every field a later version of the protocol adds
to a message's params, where a name keeps each field's meaning. It would change the params of every
request.

### Absent params refused as params given by position are `##absent-params-refused`

`live`. JSON-RPC 2.0, section 4, says that params "MAY be omitted", so it would refuse a valid
request, while an array's meaning changing with every field a later version adds, the argument
against params by position, holds of no absent params. It would change which requests a backend
answers.

### A null `params` read as an absent one `##null-params-as-absent`

`live`. JSON-RPC 2.0, section 4.2, asks a structured value, an object or an array, where `params`
is present, and null is none, so a Request object with a null `params` is no valid Request object.
It would change which lines a backend answers -32600.

### Objects of JSON-RPC 1.0 accepted as requests `##jsonrpc-1-objects`

`live`. JSON-RPC 2.0, section 3, only suggests that a server consider handling an object of
JSON-RPC 1.0, which has no member `jsonrpc`, and ventus sends none, so accepting one would serve no
message ventus sends. It would change which lines a backend answers -32600.

### A `shutdown` request before a backend exits, as LSP has `##shutdown-request`

`live`. It helps only a backend with work to finish before it exits, and a backend keeps no state
ventus relies on between requests (`design@protocol@stateless-backends`), so it has none; closing the standard input asks a backend to
exit in any language and on every platform. It would add a message to the protocol, which every
backend answers.

### A stop of a backend by signals alone, SIGTERM then SIGKILL `##signals-only-stop`

`live`. Windows has no SIGTERM, and Windows is in scope, as the owner reads
`goal@reuse-across-projects`, so a stop by signals alone would
end no backend there but by force; closing the standard input works on both. It would change what
a backend must handle to be stopped.

### Sessions with state between a backend's requests, as LSP keeps its open documents `##stateful-sessions`

`live`. Every restart of ventus or of a backend, a resumed campaign, a request cancelled by ending a
process and several processes of one backend serving parallel work would each need a message of the
protocol to rebuild or share the state. It would change what each request carries.

### A signal to the backend's process group at its stop `##process-group-signal`

`live`. The end of an executor backend leaves its tasks running for a resumed campaign, and a
signal to the group would reach a task the backend started in its group. It would change which
processes the stop of a backend ends.

### Skipping a line of a backend's standard output that is no answer, and reading on `##stray-lines-skipped`

`live`. A write that does not end with a newline joins the line written after it, so the stream
cannot be trusted after one line that is no message: reading on can take a corrupted line for an
answer, or lose one. It would change which lines a backend may write without being stopped.

### Refusing a member of a response beyond those the protocol declares `##response-members-refused`

`live`. A backend whose JSON library or framework adds a member to its responses would be stopped
at each answer and counted as failed. It would change which responses a backend may write.

### A member of a result beyond those the protocol declares read as absent `##result-members-not-judged`

`live`. ventus and a backend speak the same protocol version, so such a member is never a newer
version's: it is a mistake, and read as absent it changes what ventus does with nothing reported,
a misspelled `skip_reason` running a skipped study, a misspelled `comparator` checking by identical
bytes. Its cost argument, a type read both as a result and as params, falls to a check that
compares the input with the decoded value written back, which leaves params unjudged. It would
change which results a backend may write.

### A member of a result beyond those the protocol declares reported as a warning, the result read on `##result-members-warned`

`live`. It still reads such a member as absent, so a misspelled `skip_reason` still runs a skipped
study, reported only by a line of a log; its one advantage, a member an author adds on purpose, is
served without it by the backend's standard error and by an artifact's `warnings`. It would change
which results a backend may write.

### `initialize` decoding its whole params before it compares the protocol version `##params-before-version`

`live`. Every change of shape moves the version, so params of another shape come from a backend
of another version: decoded first, they would be answered -32602, which carries no version, and the
refusal of the version, whose data names both versions, would be lost in that case. Reading
the member `protocol` alone needs no decoding of the rest. It would change the code a backend
answers to an `initialize` of another version.

### A notification `executor/ended` from an executor backend when a task ends `##executor-ended-notification`

`live`. DRMAA2 says that an implementation "MAY decide to not deliver all events"
(`path@ventus@docs/grounding/drmaa2.md`), so a notification could be at most a hint to read the
tasks' states, which ventus would read anyway. It would add a message that a backend sends unasked,
which a backend's loop would write while no request is in flight.

### Preparation and finalisation run inside the project backend, as in the earlier tool `##work-inside-backend`

`live`. Work done inside a backend's process runs on ventus's host, where no scheduler places it,
which `goal@campaign-ends-early` asks, and has no handle a stop reaches it through, which
`goal@complete-stop` asks. It would add requests that do long work to the project role.

### An attachment declared as an artifact with a role that is never compared `##attachment-as-uncompared-artifact`

`live`. A role says how much a comparison counts, and an attachment is never compared; declared as a
checked artifact instead, a file whose bytes change on every run, an archive for instance, fails the
check of identical bytes. It would change the answer of `project/artifacts`.

### A file a study did not produce left out of the answer of `project/artifacts` `##not-produced-left-out`

`live`. Nothing would then tell an artifact the study failed to produce from one the study has none
of, while `goal@strict-verdicts` asks that a checked result missing on either side be shown. It would
change the answer of `project/artifacts`.

### The project backend interprets the selection of studies `##backend-side-selection`

`live`. Each project would invent its own syntax for selecting studies, where a selection made by
ventus on identities and labels works the same way in every project. It would add the selection to
the params of `project/studies`.

### Diagnostics on a backend's standard error alone `##diagnostics-on-stderr-only`

`live`. Standard error is free text that the supervision copies into a log and parses no line of, so
a warning that matters reaches the user only through a reading of the whole log, among the debug
lines. It would remove the skip reason and the warnings from the answers of the project role.

### A handle that keeps only the process id of a task `##pid-only-handle`

`live`. A process id gives no exit status to a process that is not the task's parent: PSI/J's local
executor, which keeps only a process id, reports exit code 0 for every job it reattached, as
measured in `path@ventus@docs/grounding/psij.md`, section "A measurement of the design session". It
would change what a handle lets an executor read.

### `executor/status` and `executor/kill` taking one handle each `##one-handle-per-call`

`live`. PSI/J, Parsl, Snakemake and Nextflow all batch their status and cancel calls, to spare the
scheduler (`path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/parsl.md`,
`path@ventus@docs/grounding/snakemake-executor-plugins.md`,
`path@ventus@docs/grounding/nextflow.md`), and one call per task sends a cluster's scheduler one
query per task. It would change the params of the executor's messages.

### Reading the states of tasks by `executor/status` alone, every polling interval `##status-polling-alone`

`live`. A dependent task would start up to one polling interval after its dependency ended. The
rival held only if that delay were the speed of a step, which `goal@campaign-ends-early` leaves out;
no step runs during it, and a core left idle until the next read is work placed later than the
resources allow, which the goal names. It would remove `executor/wait` from the executor role.

### A task description that also unsets environment variables `##env-unset`

`live`. A project that needs a clean environment wraps its command, in `env -i` for instance, so a
member every executor would have to apply serves no case the wrapper does not. It would change the
task description.

### The executor owns the launcher of a task's processes, `mpirun` or `srun` `##executor-owns-launcher`

`live`. It fights a project that has its own launcher, as TrioCFD's `trust` launches `mpirun` itself.
It would change what an executor starts for a task of several processes.

### Free arguments passed to a backend unparsed, in place of declared options `##unparsed-backend-arguments`

`live`. ventus could neither check, list nor record them by name. It would replace the option
declarations of the reply to `initialize`.

### Option values sent with every request rather than in `initialize` `##options-per-request`

`live`. The values would be repeated in every request, and two requests of one campaign could carry
different values. It would change the params of every message.

# Design

How protocol is built, and why. Its existence is argued in the root's design home,
`design@ventus@protocol-crate`.

## Transport

### Messages are JSON-RPC 2.0, written as JSON `##jsonrpc-messages`

Every message between ventus and a backend is a JSON-RPC 2.0 message written as JSON: a request,
or the response that answers it.

It derives from `goal@easy-adaptation`, read as `design@protocol@transport-framing` reads it: a
backend needs only its language's standard library, a JSON library and its standard input and
output. A JSON-RPC 2.0 message is a JSON object of a few named members, which a JSON library reads
and writes with no code generated from a description of the protocol. MCP and LSP carry JSON-RPC 2.0
too (`path@ventus@docs/grounding/mcp.md`, `path@ventus@docs/grounding/lsp.md`). The nearest rival,
gRPC as go-plugin uses it, needs code generation in every language, so a backend could not be
written with only its standard library and a JSON library (`rejected@protocol@grpc-transport`).

### Each message is one line of compact JSON, on a backend's standard input or standard output `##transport-framing`

Requests travel on a backend's standard input and answers on its standard output. Each message is
written as compact JSON, with no whitespace between tokens, and ended by a newline. A reader splits
lines on the byte 0x0A alone and removes one carriage return before it, since a writer in text mode
on Windows, Python's for instance, ends a line with CRLF, and Windows is in scope:
`goal@reuse-across-projects`, which assumes no environment of the project: the
owner reads it as covering the host a project validates on, Windows included.

The framing rests on two readings of RFC 8259, the JSON specification. Section 7 requires the
control characters U+0000 to U+001F inside a string to be escaped, so a string holds no raw
newline; section 2 lets a writer put no whitespace between tokens. A message written as compact
JSON therefore holds no raw newline, and in UTF-8 the byte 0x0A encodes only U+000A, so one line is
one message. If either reading turned false, the framing would be argued again.

It derives from `goal@easy-adaptation`, which asks that anyone can write a backend in any language;
the design reads this as a backend that needs only its language's standard library, a JSON library
and its standard input and output. Python, Rust and C++ read a line with their standard library
(`sys.stdin`, `BufRead::lines`, `std::getline`), and the owner reports that backends are expected
in Python and Rust, and possibly in C++, with shell discouraged but not ruled out. MCP's stdio
transport frames JSON-RPC 2.0 the same way (`path@ventus@docs/grounding/mcp.md`).

The nearest rival, LSP's `Content-Length` header framing, makes every author write a header parser
(`rejected@protocol@content-length-framing`).

### A backend's standard output carries protocol messages only `##stdout-protocol-only`

A backend writes nothing but protocol messages to its standard output, and lets neither a library
it calls nor a process it starts write to it.

Every line of the stream is a message (`design@protocol@transport-framing`), so a line written to
standard output by anything but the protocol corrupts the stream. go-plugin redirects a plugin's
standard output for the same reason (`path@ventus@docs/grounding/go-plugin.md`). The rival, a
reader that skips the lines that are no message, does not repair the stream: a write of another
writer that does not end with a newline joins the line of the message written after it, and that
message is lost (`rejected@protocol@stray-lines-skipped`).

### A backend writes its logs to its standard error `##logs-on-stderr`

A backend's logs go to its standard error, which the protocol leaves free for them
(`design@protocol@stdout-protocol-only`).

It derives from `goal@easy-adaptation`, read as `design@protocol@transport-framing` reads it: a
backend needs only its language's standard library, a JSON library and its standard input and
output. A backend in any language writes to standard error with its standard library, as Python's
`print(..., file=sys.stderr)` does. The supervision of a backend copies it into a log file its
caller names; what a campaign's record keeps of it is `issue@ventus@run-record-and-provenance`'s. The nearest rival, a log sent to ventus
as a protocol message, needs support in the protocol and in each backend, where standard error
needs none.

### A backend is one long-lived process that answers requests until its standard input ends `##long-lived-backend`

One process of a backend answers request after request (`design@protocol@one-request-at-a-time`),
and ends when its standard input ends. In the crate, the function `serve` returns when its input
ends, so that a Rust backend exits when ventus closes its standard input.

The nearest rival, one process per call, repeats a process's start and its `initialize` handshake,
the check of its version included, for every request, among them the requests that poll an
executor backend for the state of its tasks, about once a second for a local executor
(`rejected@protocol@process-per-call`). That this cost matters is the session's argument, an
assumption: it is not measured.

### A batch is refused: a JSON array is answered by one error -32600, never by an array of responses `##no-batches`

A line that holds a JSON array, empty or not, is answered by one error -32600, `Invalid Request`,
with a null `id`, and the serving loop goes on to the next line; ventus sends no batch. This departs
from JSON-RPC 2.0, whose section 6 asks a server to answer a batch that is not empty with an array
of responses.

MCP removed JSON-RPC batching from its protocol (`path@ventus@docs/grounding/mcp.md`,
`path@ventus@docs/grounding/json-rpc.md`). With at most one request in flight
(`design@protocol@one-request-at-a-time`), a batch would carry work that a message's params can
carry, and would ask every backend author to answer an array. The rival, batches answered as
section 6 asks, is `rejected@protocol@jsonrpc-batches`.

## Handshake

### A backend accepts only the exact protocol version sent in `initialize`, with no negotiation, and serves no request before a successful `initialize` `##version-exchange`

The first request to a backend is `initialize`, whose params carry the protocol version, the string
constant `PROTOCOL_VERSION` of the crate. A backend accepts the request only when that version
equals its own exactly. Otherwise it refuses it with the error -32001, whose data carries the
version it supports and the one requested, and it stays uninitialised. Before a successful
`initialize`, every other request with an `id` is refused with -32002, and no request reaches the
backend's handler. The codes and their data are `design@protocol@error-codes`. The request carries
one version and the reply offers none back: no negotiation exists.

Every change to the shape of a message moves `PROTOCOL_VERSION` in the same change, so that a
backend built against the earlier shape is refused at `initialize`. No test checks that a change of
shape moved the version: the rule is applied by hand.

It applies `design@ventus@no-compatibility-before-release`, which `instructions@no-compatibility`
states for a change: where a version is exchanged, a mismatch is refused, and nothing negotiates to
accept an earlier shape. A refusal is effective only when nothing is served before it, hence the
refusal of every request with an `id` before `initialize`, as LSP does with the same code
(`path@ventus@docs/grounding/lsp.md`). go-plugin also refuses any plugin whose version is not an
exact match, as measured in `path@ventus@docs/grounding/go-plugin.md`, section "A measurement of
the design session", with the command that takes it again. The refusal carries both versions, the
shape of MCP's (`path@ventus@docs/grounding/mcp.md`), so that the user learns which side to update.
The nearest rival, capability flags in place of a version, as DAP and LSP chose, keeps older
clients working, the goal that `design@ventus@no-compatibility-before-release` rejects before the
first release (`rejected@protocol@version-flags`).

### A backend declares in its reply to `initialize` the features it may lack by its nature, as named flags `##backend-capabilities`

The reply to `initialize` carries the backend's capabilities, an object of named flags, a flag
absent meaning that the feature is unsupported. A capability exists only for a feature a backend
may lack by its nature, such as supplying a reference; never to accept an earlier version of the
protocol. No flag exists in this version of the protocol.

A capability is declared at the handshake so that ventus can know what a backend lacks before any
work, and refuse a campaign that needs it when the campaign is created, not days into it
(#arg-7 of `milestone@plans@backend-protocol`). The nearest rival, no declaration, with a request
for a missing feature refused when it arrives, lets a campaign fail after hours of work. A flag
that keeps an earlier version working is the rival that `design@protocol@version-exchange` defeats
(`rejected@protocol@version-flags`): a version mismatch is refused, whatever the flags.

### A backend gives its own name and version in its reply to `initialize` `##backend-name-and-version`

The reply to `initialize` carries the backend's own name and its own version, two strings, so that
ventus can record them.

It derives from `goal@traceable-verdicts`, which asks that every verdict names the comparison or
criterion used, at which version and with which options, so that the check can be reproduced. A
project backend declares the artifacts of each study, with the kind, the comparator and the options
of each, so the declarations a check followed are those of that backend at its version, and only
the backend knows its name and its version. A reply without them would leave a check without the version of the
declarations it followed. An executor backend gives the same reply, so that one reply shape serves
both roles, and its name and its version are recorded with the run.

### The protocol has two roles, `project` and `executor`, one for each thing ventus is adapted to `##project-and-executor-roles`

A backend serves the role `project` or the role `executor`: a project backend adapts ventus to a
project, and an executor backend to the computing resources that run tasks, as
`design@ventus@backend-term` names them. No other role exists, and a reply that names another is an
invalid reply.

It derives from `goal@easy-adaptation`, which names two things adapted, a project and the computing
resources that run its tasks: each role adapts one of them. The nearest rival, a third role through
which a project brings comparators of its own, is gone with the comparators a project brings
(`design@ventus@builtin-comparators-only`, `rejected@ventus@comparator-role`).

### A backend process holds exactly one role, which its reply to `initialize` declares as one value `##one-role-per-backend-process`

The reply to `initialize` carries the member `role`, whose value is one of the roles of
`design@protocol@project-and-executor-roles`. ventus starts a process of its own for each role it
needs of a backend, and a reply whose `role` is missing is an invalid reply. Parallel work still
takes several processes of one backend, each holding the same role
(`design@protocol@one-request-at-a-time`).

The nearest rival, several roles held by one process and declared as a list, served a project that
ships its own comparisons beside its project backend, and a project brings no comparator
(`design@ventus@builtin-comparators-only`, `rejected@protocol@several-roles-per-process`). Asked
whether one program would serve both a project and computing resources, the owner reported seeing
little reason to bundle the two roles, finding them fairly orthogonal; a program may still serve
either role, one per process (`design@protocol@program-may-serve-either-role`), and no case of one
process that must serve both roles was found. With one role, a backend answers the methods of that
role alone, and ventus reads one value to know which methods it may send. If a case of one process
that must serve both roles were found, the decision would be argued again.

### One program may serve either role, one role per process, chosen by its argv `##program-may-serve-either-role`

Nothing in the protocol ties a role to a program: a program may serve the role `project` in one
process and the role `executor` in another, the role of each process chosen by the argv that ventus
starts it with. How a project says which argv serves which role is
`issue@ventus@graph-engine-and-local-executor`'s to decide.

The protocol sees processes, not programs, and the reply of each process declares its one role
(`design@protocol@one-role-per-backend-process`), so ventus knows what each process serves whatever
program it runs. The nearest rival, one program per role, would forbid a backend's author to ship
one binary that serves either role, a constraint that no check of the protocol needs. ventus's own
backends, which speak the protocol as an external backend does
(`design@ventus@builtin-through-protocol`), may then ship in one binary with no exception to it.

### The params of `initialize` are given by name, as an object, and params given by position are refused `##initialize-params-by-name`

An `initialize` whose params are an array, or absent, does not decode, and is answered -32602,
`Invalid params`, before any comparison of versions (`design@protocol@initialize-refusal-order`).

JSON-RPC 2.0, section 4.2, lets params be given by position or by name. By name, each field of
`initialize` is known by the name the protocol gives it; by position, the meaning of an array would
change with every field a later version of the protocol adds
(`rejected@protocol@initialize-params-by-position`). The JSON library the crate uses decodes a
structure from an array of its fields in order, so the refusal is a rule of the serving loop.

### An `initialize` after a successful one is refused before its params and its version are judged `##initialize-refusal-order`

An `initialize` after a successful one is refused with -32004 whatever its params and its version:
row 6 of `design@protocol@error-codes`, before rows 7 and 8. Its answer must tell ventus that the
handshake already succeeded. The rival, which judges the params and the version first, would answer
a second `initialize` carrying another version with -32001, whose row says that the loop stays
uninitialised, while the loop stays initialised by the first.

That the params are judged before the version, row 7 before row 8, is no choice of its own: the
version is one of the params, so it is compared only once the params decode.

## The serving loop

### The protocol allows at most one request in flight to a backend process `##one-request-at-a-time`

A request is sent to a backend process only once the previous one is answered. The protocol has no
message that cancels a request: a request no
longer wanted ends with the backend's process, and parallel work takes several processes of a
backend.

A backend is then a loop that reads one line, answers it, and reads the next. In the crate, a Rust
backend implements the trait `Backend` and runs the function `serve`.

It derives from `goal@easy-adaptation`, read as for `design@protocol@transport-framing`: a backend
needs no threads, no asynchronous input and output and no handling of a cancellation that arrives
during a request, in Python, C++ or shell. LSP and DAP show the alternative: a cancellation or a
progress message requires a server to read its input while it works on a request, which a
single-threaded loop does not (`path@ventus@docs/grounding/lsp.md`,
`path@ventus@docs/grounding/dap.md`). Ending a process loses only the request in flight, since a
backend keeps no state that ventus relies on between requests (`design@protocol@stateless-backends`). The
nearest rival, concurrent requests with LSP's cancellation and notifications, makes every backend
author write concurrent code (`rejected@protocol@concurrent-requests`).

### Only ventus starts an exchange: a backend sends no request and no notification `##only-ventus-initiates`

A backend writes a message to its standard output only to answer a request of ventus.

It derives from `goal@easy-adaptation`, read as for `design@protocol@transport-framing`: a backend
needs no threads and no asynchronous input and output, in Python, C++ or shell; and a backend has
nothing to ask ventus, since each request carries what the backend needs to answer it
(`design@protocol@stateless-backends`). Its cost: a backend
never tells ventus that something happened, so ventus asks, and an executor backend is polled for
the end of its tasks: a dependent task can start up to one polling interval after its dependency
ends. The nearest rival, a notification from an executor backend when a task ends, could be at most
a hint to poll, since DRMAA2 lets notifications drop events
(`path@ventus@docs/grounding/drmaa2.md`); LSP's notifications are part of the rival
`rejected@protocol@concurrent-requests`.

### The serving loop neither answers a notification nor passes it to the backend `##notification-not-served`

A request with no `id`, a notification, gets no answer, and the serving loop does not call the
backend for it: it reads the next line. No message this version of the protocol defines is a
notification.

Answering one is ruled out by JSON-RPC 2.0, section 4.1: "The Server MUST NOT reply to a
Notification". Passing it to the backend is the protocol's own restriction, not a reading of
section 4.1, which forbids only the reply and still calls a notification a Request object: the
protocol defines no notification for a backend to act on, so the trait `Backend` has no method
that receives one.

### A value is a request only when it meets every requirement JSON-RPC 2.0 sets on a Request object `##request-envelope`

A JSON value read from a line is a request only when it is an object whose member `jsonrpc` is
exactly "2.0", whose `method` is a string, whose `params` is absent, an object or an array, and
whose `id`, where present, is a string, a number or null. Any other value is answered -32600,
`Invalid Request`, with a null `id`. A request whose `id` is null is answered, since section 4.1
calls a notification a Request object with no `id` member.

It reads JSON-RPC 2.0, section 4. A `params` of null is no request, since section 4.2 asks a
structured value where `params` is present, and null is none
(`rejected@protocol@null-params-as-absent`). An object of JSON-RPC 1.0, with no member `jsonrpc`,
is no request either: section 3 only suggests that a server consider handling one, and ventus
sends none (`rejected@protocol@jsonrpc-1-objects`).

### Members of a request, and of the params of `initialize`, beyond those the protocol declares are not judged `##unknown-members-not-judged`

A request whose envelope holds a member beyond `jsonrpc`, `method`, `params` and `id`
(`design@protocol@request-envelope`) is judged as if that member were absent, and so are params of
`initialize` that hold a member beyond those its type declares.

JSON-RPC 2.0, section 4, lists the members of a Request object and says nothing of other members,
so both this rule and its rival conform to it. The rival refuses such a member, with -32600 in an
envelope and -32602 in the params of `initialize`. The session chose not judging them over refusing
them, which no goal ranks. The cost of the choice: a member that a sender misspells, or adds by
mistake, is not reported. The cost of the rival: every backend, in every language, checks the
members of each message it reads. An argument or a fact that ranks the two reopens the choice.

### Members of a response, and of its error object, beyond those the protocol declares are not judged `##response-members-not-judged`

A response a backend writes, whose envelope holds a member beyond `jsonrpc`, `id`, `result` and
`error`, or whose error object holds one beyond `code`, `message` and `data`, is read as if that
member were absent. A string member `method` is no such member: it is the member the protocol
declares for a request, and an object that holds it is a request or a notification, no answer,
whatever else it holds (`design@protocol@stray-line-stops-the-process`).

JSON-RPC 2.0, sections 5 and 5.1, list the members of a Response object and of its error object and
say nothing of others, so the rival conforms too: it refuses such a member, and the line is then no
answer, which stops the backend's process. It derives from `goal@easy-adaptation`, read as covering
the library a backend writes its JSON with: under the rival, a backend whose library or framework
adds a member to its responses is stopped at each answer and counted as failed
(`rejected@protocol@response-members-refused`). The cost of the rule: a member a backend adds by
mistake is not reported, nor a misspelled member beside a well-formed `result` or `error`; a
response whose only `result` or `error` is misspelled is still refused, since a response holds
exactly one of them.

### A refusal takes the code JSON-RPC 2.0 defines for it, in the meaning the specification gives it, or a code of the range it leaves to servers `##error-codes`

The serving loop answers each line it reads by the first row of this table that matches it, the
line's ending removed first, as `design@protocol@transport-framing` says. An error answers with the
request's `id`, or with a null `id` where the line yields none. Each `message` is the fixed phrase
of the table.

| order | the line | answer | code | `message` | data |
| --- | --- | --- | --- | --- | --- |
| 1 | empty (`design@protocol@empty-line-skipped`) | none: the line is skipped | - | - | - |
| 2 | not valid UTF-8, or not one JSON value | error, null `id` | -32700 | `Parse error` | the line without its ending, as a string, decoded with U+FFFD replacing each invalid sequence |
| 3 | a JSON array (`design@protocol@no-batches`), or a value that is no request (`design@protocol@request-envelope`), a response object included | error, null `id` | -32600 | `Invalid Request` | none |
| 4 | a notification, a request with no `id` (`design@protocol@notification-not-served`) | none: neither answered nor passed to the backend | - | - | - |
| 5 | before a successful `initialize`, any method but `initialize`, an unknown one included | error | -32002 | `Not initialized` | none |
| 6 | `initialize` after a successful one (`design@protocol@initialize-refusal-order`) | error | -32004 | `Already initialized` | none |
| 7 | `initialize` whose params do not decode (`design@protocol@initialize-params-by-name`) | error | -32602 | `Invalid params` | none |
| 8 | `initialize` with a protocol version other than the crate's | error, and the loop stays uninitialised | -32001 | `Protocol version refused` | `supported`, `requested` |
| 9 | `initialize` otherwise | the backend's reply | - | - | - |
| 10 | any other method, which the loop passes to the backend's handler: a method it does not serve | error | -32601 | `Method not found` | none |
| 11 | the same: params that do not match the method's type | error | -32602 | `Invalid params` | a string saying why |
| 12 | the same: the handler failed while answering | error | -32603 | `Internal error` | a string saying why |
| 13 | the same: the handler answered | the result, written as the member `result`, a null included | - | - | - |

-32700 and -32600 to -32603 are the codes JSON-RPC 2.0 defines, each used in the meaning its
section 5.1 gives it. -32603, "Internal JSON-RPC error", is read as an internal error of the
server, which a backend is: the words admit an error inside the server as well as one of its
JSON-RPC layer alone. A second `initialize` is a valid Request object, so it takes a code of its
own rather than -32600, which section 5.1 defines as "The JSON sent is not a valid Request
object." (`rejected@protocol@second-initialize-invalid-request`). The protocol's own refusals take
codes of -32000 to -32099, the range JSON-RPC 2.0 leaves to implementation-defined server errors:
-32002 is LSP's ServerNotInitialized (`path@ventus@docs/grounding/lsp.md`), and the session chose
-32001 and -32004 within the range. A refusal under its own code tells ventus which condition
failed; why it failed is in its data (`design@protocol@error-data-says-why`). A null `result` is
written because section 5 requires the member `result` on success.

### An error whose reason comes from the line read or from the backend carries that reason in its data, so that ventus records it `##error-data-says-why`

The data of rows 2, 11 and 12 of the table of `design@protocol@error-codes` says why: the line
without its ending for row 2, and the string of the backend's handler for rows 11 and 12. The
`message` stays the fixed phrase of the table.

A refusal's code tells ventus which condition failed, and its data tells it why, so that ventus can
record why a backend refused a line or failed. JSON-RPC 2.0, section 5.1, gives each member its
place: `message` is "A String providing a short description of the error", which "SHOULD be limited
to a concise single sentence", and `data` "contains additional information about the error", its
value "defined by the Server". The nearest rival, an error that carries its code alone and leaves
the reason to the backend's standard error, loses the tie between the reason and the request it
answers: standard error is free text copied into a log that the supervision parses no line of, and
every instance of the backend, its restarts included, appends to the same log
(`design@protocol@logs-on-stderr`). The reason carried in `message` instead would not be the concise
single sentence section 5.1 asks of it: a line read, or a handler's text, has any length.

### An empty line is skipped, with no answer `##empty-line-skipped`

A line that holds nothing once its ending is removed gets no answer: the serving loop reads the
next line. A line of whitespace only is not empty, and is answered -32700, row 2 of
`design@protocol@error-codes`.

JSON-RPC 2.0, section 5.1, gives -32700 to "Invalid JSON was received by the server." An empty line
holds no byte but its ending, so nothing was received for it that could be invalid, and it holds no
request to answer: an error would answer no request ventus sent. A line of whitespace holds bytes,
which RFC 8259, section 2, reads as no JSON text, so invalid JSON was received. The nearest rival,
-32700 for an empty line too, would answer a line that carries no message.

### On a point JSON-RPC 2.0 and RFC 8259 leave open, the serving loop adds no rule of its own to what its JSON library reads `##points-left-open`

The serving loop takes each such point as the JSON library reads it:

- a member named twice in one object takes its last value;
- a byte order mark before a line, a string holding an escaped lone surrogate, a value nested 128
  levels deep or more, the request object counting as one, and a number beyond the range the
  library reads are refused as a line that is not one JSON value, -32700: RFC 8259 lets a
  parser that meets a byte order mark ignore it "rather than treating it as an error" (section 8.1),
  so it may treat it as one, and lets a parser limit the character contents of strings, a lone
  surrogate among them, the depth of nesting and the range of numbers (section 9); a result the
  backend returns is written at any depth, so a result nested that deep cannot be read back by a
  reader with the same limit. The limit of 128 levels is serde_json's default at 1.0.154, the
  version `path@ventus@Cargo.lock` locks: its `Deserializer::new` sets `remaining_depth: 128`, in
  its file src/de.rs. The test
  `value_nested_128_levels_deep_is_a_parse_error_and_127_levels_are_answered` of
  `path@protocol@tests/serve.rs` measures it through the serving loop;
- an `id` is answered with the JSON value read, so a number read with a loss of precision is
  echoed as read, which RFC 8259, section 9, permits;
- a method whose name begins with `rpc.` is judged like any other method;
- a line has no bound on its length, and the error -32700 quotes it whole.

ventus is the one client of the serving loop, and it sends none of these cases, but integer ids,
which are echoed exactly. The rival, a rule of the loop's own on each point, would serve no message
ventus sends. The session chose the library's readings over rules of the loop's own, which no goal
ranks; an argument or a fact that ranks the two reopens the choice. The params of `initialize` are
the exception, `design@protocol@initialize-params-by-name`.

## Supervision of a backend

### A backend keeps no state in memory that ventus relies on between two requests `##stateless-backends`

Each request carries what the backend needs to answer it, such as a study's identity, the run's
directory or the handles of tasks, and any file a backend writes for a task is found again from the
request and the handle. A backend may keep a cache, and never needs it to answer.

A process of a backend can then end at any time and lose only the request in flight
(`design@protocol@one-request-at-a-time`): a backend restarted after a failure
(`design@protocol@bounded-restart`), a ventus restarted while its tasks run, a resumed campaign, a
request cancelled by ending the process, and several processes of one backend serving parallel work
all need no message of their own. Snakemake and Parsl pass the list of jobs in at every status call
for the same reason (`path@ventus@docs/grounding/snakemake-executor-plugins.md`,
`path@ventus@docs/grounding/parsl.md`). The nearest rival, sessions with state as LSP keeps its
open documents, makes every restart of ventus or of a backend a question the protocol must answer
(`rejected@protocol@stateful-sessions`).

### A backend inherits the environment of the process that runs ventus `##backend-environment`

The supervision starts a backend with ventus's environment, unchanged.

It derives from `goal@reuse-across-projects`, which says that ventus assumes no environment of the
project: the variables a project's backend needs are the project's, as TrioCFD's backend needs those
that TRUST sets, and a secret the backend uses travels this way. No rival was proposed against the
inheritance.

### ventus stops a backend by closing its standard input, then asking its process to terminate, then ending it forcibly `##stop-sequence`

| step | Unix | Windows |
| --- | --- | --- |
| 1 | close the standard input | close the standard input |
| 2 | wait | wait |
| 3 | SIGTERM to the backend's process | skipped: no request exists beyond closing the standard input |
| 4 | wait | skipped with step 3 |
| 5 | SIGKILL | `TerminateProcess` |

The stop ends at the first step after which the process has ended, and reports that step. The
caller sets the two waits; by default the first is 2 seconds, go-plugin's wait before it kills a
plugin whose client it closed (`path@ventus@docs/grounding/go-plugin.md`), and the second 10
seconds, the earlier tool's wait between SIGTERM and SIGKILL, `TERMINATE_GRACE_S` in
`path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`, lines 55 and 56, on
TrioCFD's branch `next`.

A backend exits when its standard input ends (`design@protocol@long-lived-backend`), so one that
keeps that rule ends at step 1, in any language and on Unix and Windows alike; Windows is in scope:
`goal@reuse-across-projects`, which assumes no environment of the project: the
owner reads it as covering the host a project validates on, Windows included. The later steps
end a backend that does not keep it, so that a stop always ends the process, as
`goal@complete-stop` asks of all of a campaign's work. MCP's standard-input transport stops a server
by the same sequence (`path@ventus@docs/grounding/mcp.md`). The rival of the first step, a
`shutdown` request as LSP has, helps only a backend with work to finish before it exits, and a
backend keeps none (`design@protocol@stateless-backends`, `rejected@protocol@shutdown-request`).
The rival that stops by signals alone ends a backend on Windows only by force
(`rejected@protocol@signals-only-stop`).

### The stop signals the backend's process alone, never its process group `##signal-the-process-alone`

Steps 3 and 5 of `design@protocol@stop-sequence` reach the process the supervision started, and no
other process of its group.

The end of an executor backend leaves its tasks running, so that a resumed campaign keeps them
(`goal@resumable-campaigns`); a signal to the backend's process group would also reach a task the
backend started in its group. The earlier tool signals a study's whole group, a study being the
process tree it runs, which a backend is not (`rejected@protocol@process-group-signal`).

### A backend that does not answer `initialize` within a start timeout is stopped, and its start fails `##start-timeout`

The supervision sends `initialize` when it starts a backend's process, and waits for its answer no
longer than the start timeout, whatever the backend writes meanwhile, or, where the process ended
before the timeout, than the reading of the lines it wrote, at most one second more: it then stops
the process by `design@protocol@stop-sequence` and reports the start as failed, with the backend's
name. The caller sets the timeout; by default it is 1 minute,
go-plugin's `StartTimeout` (`path@ventus@docs/grounding/go-plugin.md`). How long ventus waits for
the answer to any other request is `issue@ventus@graph-engine-and-local-executor`'s to decide.

A backend that never answers would otherwise hold a campaign at its start with nothing reported, and
`goal@unattended-campaigns` asks that a long campaign run to its end without the user. The rival,
no timeout, leaves that wait unbounded.

### A backend whose process failed is started again for the next request, until its failures within a window reach a bound `##bounded-restart`

A process of a backend fails when it crashes, its standard output or its process ending, or its
standard input refusing a write, while a request is in flight or before the next one is written; when the supervision stops it for a
line that is no answer (`design@protocol@stray-line-stops-the-process`); and when its start fails.
The next request starts a new process. Once the failures within a window of time reach a bound, the
backend is failed, and no process of it is started again. The caller sets the bound; by default it
is 5 failures within 180 seconds, the bound at which VS Code stops restarting a language server that
crashes (`path@ventus@docs/grounding/lsp.md`).

A restart loses only the request in flight, since a backend keeps no state ventus relies on
(`design@protocol@stateless-backends`). The bound counts failures within a window, not in total, so
that a backend that fails now and then over a campaign of days is restarted without the user, as
`goal@unattended-campaigns` asks, where a bound on the total would end that campaign. A start that
fails before any process exists, its log or its program missing, counts too: such a backend would
otherwise be tried again on every request. The rivals:
no restart, which ends such a campaign at the first failure; a restart with no bound, which starts
again without end a backend that fails at every start, or that writes a line that is no answer on
every request, each request paying for a start. VS Code counts crashes alone; every failure ventus
counts leaves the backend with no process to serve the next request, as a crash does, so the bound
keeps the meaning of its source, how many times a backend may need a new process within the
window.

### A request whose backend process failed is not sent again `##lost-request-not-resent`

When the process that holds a request fails, the request fails with the backend's name, and the
supervision does not send it to the next process: the caller decides whether to send it again.

ventus cannot tell whether the failed process acted on the request before it failed: an
`executor/start` may have started a task. The rival, sending it again to the next process, could
start that task twice. Whether a given request is safe to repeat is known only to the code that
sends it.

### ventus takes from a backend's standard output only the answer to the request in flight, and stops a process that writes any other line but an empty one `##stray-line-stops-the-process`

While a request is in flight, an empty line is skipped, as the serving loop skips one
(`design@protocol@empty-line-skipped`): it holds no byte, so it can neither be a message nor join a
message. The answer is a response whose `id` is the request's, or an error whose `id` is null,
which JSON-RPC 2.0, section 5, gives a server that could not read the request's `id`: with one
request in flight it answers that one. An error reaches the caller with its code, its `message` and
its data, but a refusal of the protocol's version, which reaches it as the two versions its data
names. Any other line fails the request with the backend's name, the line and why it is no answer:
a line that is not valid UTF-8, not one JSON value, or one the JSON library refuses at one of its
limits (`design@protocol@points-left-open`); a JSON object that holds a string `method`, a request
or a notification, which a backend never sends (`design@protocol@only-ventus-initiates`); a value
that is no JSON-RPC 2.0 response; a response with another `id`. A line the backend wrote while no
request was in flight, and that ventus has read before it writes the next request, fails that
request the same way, before it is written; one still in the pipe then is read after, and fails it
once written. The process is then stopped, and the failure counts
(`design@protocol@bounded-restart`).

A stream that carried one line that is no message cannot be trusted for the next: a write that does
not end with a newline joins the line of the message written after it
(`design@protocol@stdout-protocol-only`), so the rival, skipping the line and reading on, can take a
corrupted line for an answer or lose one (`rejected@protocol@stray-lines-skipped`). The error names
the backend and quotes the line, so that the author finds the write that does not belong to the
protocol, a debug print for instance.

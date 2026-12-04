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
backend built against the earlier shape is refused at `initialize`. A test of
`path@protocol@tests/reference.rs` checks the rule for what the schema shows: the committed
reference document records the version beside
the SHA-256 of the schema generated under it, the generator writes that pair anew only when the
version changes or where no document is committed, and the test fails when the schema's hash differs under the same version
(`design@protocol@protocol-source`). A change of a message's meaning that the schema does not
show, such as a rule the reference document states in prose, still moves the version by hand.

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
protocol. The one flag of this version of the protocol is `reference`, which a project backend that
answers `project/reference` declares (`design@protocol@reference-supply`).

A capability is declared at the handshake so that ventus can know what a backend lacks before any
work, and refuse a campaign that needs it when the campaign is created, not days into it
(`design@ventus@capability-refused-at-creation`). The nearest rival, no declaration, with a request
for a missing feature refused when it arrives, is the rival that head defeats. A flag that keeps
an earlier version working is the rival that `design@protocol@version-exchange` defeats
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

### The params of every message are given by name, as an object, and params given by position are refused `##initialize-params-by-name`

ventus gives the params of every request as an object, `{}` where a message has none. An
`initialize` whose params are not an object holding a string member `protocol`, an array among
them, is answered -32602, `Invalid params`, before any comparison of versions
(`design@protocol@version-before-params`). For every other message, the function
`decode_params` of the crate, which a Rust backend calls in its handler, refuses params that are
an array, or any other value that is not an object, as `HandlerError::InvalidParams`, answered
-32602, absent params excepted (`design@protocol@absent-params-read-as-empty`).

JSON-RPC 2.0, section 4.2, lets params be given by position or by name. By name, each field of a
message's params is known by the name the protocol gives it; by position, the meaning of an array
would change with every field a later version of the protocol adds
(`rejected@protocol@initialize-params-by-position`). The JSON library the crate uses decodes a
structure from an array of its fields in order, so the refusal is a rule of the serving loop for
`initialize`, and of `decode_params` for the other messages.

### Absent params of a message are read as `{}`, the params ventus sends where a message has none `##absent-params-read-as-empty`

The function `decode_params` of the crate reads the params of a request that has none as `{}`,
and decodes them into the message's type, which refuses them where the type has a required member.
The serving loop answers an `initialize` with no params -32602, row 7 of
`design@protocol@error-codes`, since absent params are no object holding a member `protocol`.

JSON-RPC 2.0, section 4, says that params "MAY be omitted", and
`design@protocol@request-envelope` admits a request without them. The nearest rival refuses absent
params as it refuses an array: it would refuse a valid request, while the argument of
`design@protocol@initialize-params-by-name`, that an array's meaning changes with every field a
later version adds, holds of no absent params (`rejected@protocol@absent-params-refused`).

### An `initialize` after a successful one is refused before its params and its version are judged `##initialize-refusal-order`

An `initialize` after a successful one is refused with -32004 whatever its params and its version:
row 6 of `design@protocol@error-codes`, before rows 7 to 10. Its answer must tell ventus that the
handshake already succeeded. The rival, which judges the params and the version first, would answer
a second `initialize` carrying another version with -32001, whose row says that the loop stays
uninitialised, while the loop stays initialised by the first.

### `initialize` compares the protocol version before it decodes the rest of its params `##version-before-params`

The params of `initialize` are first read as an object holding a string member `protocol`, -32602
where they are not (row 7 of `design@protocol@error-codes`); the version is then compared, -32001
where it differs (row 8); only then are the whole params decoded, -32602 where they do not (row 9),
and the backend asked, -32003 where it refuses an option value (row 10).

Every change of a message's shape moves the protocol version (`design@protocol@version-exchange`),
and the params of `initialize` are a message's shape too. Under the rival, which decodes the whole
params first, a backend of another version that receives params of another shape than its own
answers -32602, which carries no version, so the supervision reports the start refused, not the
version refused: the
refusal of a version, whose data tells the user which side to update, would be lost exactly where
the version moved with the params. Reading the one member `protocol` alone needs no decoding of the
rest, so nothing forces the params to be judged whole before the version
(`rejected@protocol@params-before-version`).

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
nothing to ask ventus, since `initialize` and each later request carry what the backend needs to
answer it (`design@protocol@stateless-backends`). Its cost: a backend
never tells ventus that something happened, so ventus asks, and an executor backend is asked for
the end of its tasks. `executor/wait` answers as soon as one of the tasks it names changes state
(`design@protocol@executor-wait`), so the delay between a task's end and the start of a dependent
task is each executor's own, where polling by `executor/status` alone would add up to one polling
interval. The nearest rival, a notification from an executor backend when a task ends, could be at
most a hint to poll, since DRMAA2 lets notifications drop events
(`path@ventus@docs/grounding/drmaa2.md`, `rejected@protocol@executor-ended-notification`); LSP's
notifications are part of the rival `rejected@protocol@concurrent-requests`.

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

### Members of a request, and of its params, beyond those the protocol declares are not judged `##unknown-members-not-judged`

A request whose envelope holds a member beyond `jsonrpc`, `method`, `params` and `id`
(`design@protocol@request-envelope`) is judged as if that member were absent, and so are the params
of any message that hold a member beyond those its type declares, in the serving loop for
`initialize` and in `decode_params` for the other messages.

JSON-RPC 2.0, section 4, lists the members of a Request object and says nothing of other members,
so both this rule and its rival conform to it. The rival refuses such a member, with -32600 in an
envelope and -32602 in params. The session chose not judging them over refusing
them, which no goal ranks. The cost of the choice: a member that a sender misspells, or adds by
mistake, is not reported. The cost of the rival: every backend, in every language, checks the
members of each message it reads. An argument or a fact that ranks the two reopens the choice.

### Members of a response's envelope and of its error object beyond those the protocol declares are not judged `##response-members-not-judged`

A response a backend writes, whose envelope holds a member beyond `jsonrpc`, `id`, `result` and
`error`, or whose error object holds one beyond `code`, `message` and `data`, is read as if that
member were absent. A string member `method` is no such member: it is the member the protocol
declares for a request, and an object that holds it is a request or a notification, no answer,
whatever else it holds (`design@protocol@stray-line-stops-the-process`). The members of a result
are judged (`design@protocol@result-members-refused`).

JSON-RPC 2.0, sections 5 and 5.1, list the members of a Response object and of its error object and
say nothing of others, so the rival conforms too: it refuses such a member, and the line is then no
answer, which stops the backend's process. It derives from `goal@easy-adaptation`, read as covering
the library a backend writes its JSON with: under the rival, a backend whose library or framework
adds a member to its responses is stopped at each answer and counted as failed
(`rejected@protocol@response-members-refused`). The cost of the rule: a member a backend adds by
mistake is not reported, nor a misspelled member beside a well-formed `result` or `error`; a
response whose only `result` or `error` is misspelled is still refused, since a response holds
exactly one of them.

### A result holding a member its type does not read is refused, but in an open dictionary whose keys are names `##result-members-refused`

A result, the reply to `initialize` or the result of a role message, is refused when it, or an
object it holds, holds a member beyond those its type declares. The refusal names the member's
path, such as `studies[1].skip_reson`. An object whose members its type reads as alternatives
counts the same: an `ended` state holding both `exit_code` and `signal`
(`design@protocol@task-states`) is refused, naming the member its type drops. The open
dictionaries, whose keys are names that the project or the executor chooses, hold no such member:
a task's env and resources, an executor's capacities, the `resolved` of `project/provenance`, a
comparator's options, and a handle, which is any JSON value. A declared member written with the
value its type writes as absent, such as `"reference": false` or `"detail": null`, is read, and
accepted.

In the crate, the function `decode_result` reads a result by this rule, so the types need no rule
of their own: a type that serves both as a result and as params, as the task description does for
the result of `project/tasks` and the params of `executor/start`, keeps the rule of params
(`design@protocol@unknown-members-not-judged`). The supervision decodes the reply to `initialize`
with it, and reports a refused reply as invalid, naming the path; the items that build the
behaviour of the role messages decode their results with it.

ventus and a backend speak exactly the same protocol version (`design@protocol@version-exchange`),
so a member the version does not declare is never a member of a newer version: it is a mistake of
the backend's author, who writes a result, where a library writes the envelope
(`design@protocol@response-members-not-judged`). Read as absent, such a member changes what ventus
does with nothing reported: a misspelled `skip_reason` runs a skipped study, a misspelled
`comparator` checks an artifact by identical bytes, a misspelled flag `reference` reads as
unsupported, and a misspelled `walltime_s` runs a task with none. The rival that reads them as
absent loses to that argument (`rejected@protocol@result-members-not-judged`). The rival that
reports them as a warning and reads the result on still reads such a member as absent, so a
misspelled `skip_reason` still runs a skipped study, reported only by a line of a log; its one
advantage, a member an author adds on purpose, is served without it by standard error
(`design@protocol@logs-on-stderr`) and by an artifact's `warnings`
(`design@protocol@backend-diagnostics`) (`rejected@protocol@result-members-warned`).

The cost of the rule: a misspelled key of an open dictionary is a name like any other, and is not
refused: `{"cores": 2, "procesess": 4}` is a task of one process asking 4 of a resource named
`procesess`, whose outcome where the executor declares no such resource is
`issue@ventus@scheduling-policy`'s.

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
| 7 | `initialize` whose params are not an object holding a string member `protocol` (`design@protocol@initialize-params-by-name`, `design@protocol@version-before-params`) | error | -32602 | `Invalid params` | none |
| 8 | `initialize` with a protocol version other than the crate's | error, and the loop stays uninitialised | -32001 | `Protocol version refused` | `supported`, `requested` |
| 9 | `initialize` whose params do not otherwise decode | error | -32602 | `Invalid params` | none |
| 10 | `initialize` with an option value the backend refuses (`design@protocol@option-values-in-initialize`) | error, and the loop stays uninitialised | -32003 | `Option refused` | `option`, `reason` |
| 11 | `initialize` otherwise | the backend's reply | - | - | - |
| 12 | any other method, which the loop passes to the backend's handler: a method it does not serve | error | -32601 | `Method not found` | none |
| 13 | the same: params that do not match the method's type | error | -32602 | `Invalid params` | a string saying why |
| 14 | the same: the handler failed while answering | error | -32603 | `Internal error` | a string saying why |
| 15 | the same: the handler answered | the result, written as the member `result`, a null included | - | - | - |

-32700 and -32600 to -32603 are the codes JSON-RPC 2.0 defines, each used in the meaning its
section 5.1 gives it. -32603, "Internal JSON-RPC error", is read as an internal error of the
server, which a backend is: the words admit an error inside the server as well as one of its
JSON-RPC layer alone. A second `initialize` is a valid Request object, so it takes a code of its
own rather than -32600, which section 5.1 defines as "The JSON sent is not a valid Request
object." (`rejected@protocol@second-initialize-invalid-request`). The protocol's own refusals take
codes of -32000 to -32099, the range JSON-RPC 2.0 leaves to implementation-defined server errors:
-32002 is LSP's ServerNotInitialized (`path@ventus@docs/grounding/lsp.md`), and the session chose
-32001, -32003 and -32004 within the range. A refusal under its own code tells ventus which condition
failed; why it failed is in its data (`design@protocol@error-data-says-why`). A null `result` is
written because section 5 requires the member `result` on success.

### An error carries in its data the line that does not parse, or the text the backend gives for its refusal, so that ventus records why `##error-data-says-why`

The data of rows 2, 10, 13 and 14 of the table of `design@protocol@error-codes` says why: the line
without its ending for row 2, the option refused and the reason the backend's `initialize` gives
for row 10, and the string the backend's handler gives for rows 13 and 14. The other errors, rows 3,
5, 6, 7, 9 and 12, carry no data: each is a fixed condition of the table, with no text of the
backend's own to carry, and its code and its row name it. The `message`
stays the fixed phrase of the table.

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
ranks; an argument or a fact that ranks the two reopens the choice. The params of every message
are the exception: the library decodes a structure from an array, and params given by position are
refused, by the serving loop for `initialize` and by `decode_params` for the other messages
(`design@protocol@initialize-params-by-name`).

## Supervision of a backend

### A backend keeps no state in memory that ventus relies on between two requests, beyond what `initialize` gave it `##stateless-backends`

What `initialize` gives a backend, the protocol version and the values of its options
(`design@protocol@option-values-in-initialize`), every process of it receives before any other
request. Each other request carries the rest of what the backend needs to answer it, such as a
study's identity, the run's directory or the handles of tasks, and any file a backend writes for a
task is found again from the request and the handle. A backend may keep a cache, and never needs it
to answer.

A process of a backend can then end at any time and lose only the request in flight
(`design@protocol@one-request-at-a-time`): a backend restarted after a failure
(`design@protocol@bounded-restart`), a ventus restarted while its tasks run, a resumed campaign, a
request cancelled by ending the process, and several processes of one backend serving parallel work
all need no message of their own. Snakemake and Parsl pass the list of jobs in at every status call
for the same reason (`path@ventus@docs/grounding/snakemake-executor-plugins.md`,
`path@ventus@docs/grounding/parsl.md`). What `initialize` gives is no state a restart loses,
since the supervision sends the same `initialize` to every process it starts, its restarts
included. The nearest rival, sessions with state as LSP keeps its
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

## The source of the protocol

### The Rust types of the crate are the source of the protocol, and its JSON Schema and reference document are generated from them and checked current by a test `##protocol-source`

The types of the messages in the crate define the protocol. The module `reference` of the crate
generates two committed files from them: `path@protocol@reference/protocol.schema.json`, a JSON
Schema derived by the crate `schemars`, and `path@protocol@reference/protocol.md`, the reference
document an author of a backend reads in any language. The document states:

- the rules no type carries, each for an author of a backend, these among them: the one-line
  framing, a line split on the byte 0x0A alone; standard output for answers only, and logs on standard error; one request at
  a time, and no request or notification from a backend; no batch; params by name; the exact
  version; one role per process; the stop a backend obeys; statelessness; stable study identities;
  a handle any process reads, exit status included; no task inheriting the executor's standard
  input or standard output; `project/artifacts` asked after a failed task too; an attachment never
  checked; an artifact of a kind ventus provides, with a comparator of ventus where it names one;
  no option removing an artifact; a resume comparing the provenance the backend reports;
- the table of `design@protocol@error-codes`, with its order and its fixed messages;
- an example of the params and of the result of each message, `initialize` once per role;
- every type rendered from the schema in plain JSON terms, an enum as an object whose named member
  tells its variant, or as alternatives each stated in JSON terms.

A C++ author can generate types from the schema.

`cargo x protocol-reference` writes both files, by running the tests of
`path@protocol@tests/reference.rs` with the variable `VENTUS_PROTOCOL_REFERENCE` set to `write`.
Without the variable, a test of that file fails when a committed file differs from what the types
generate, and names the command, so a stale file fails the gate `test` with no gate of its own
(`design@xtask@one-gates-verdict`); another reads each example of the document back through its
type. The document records the protocol version beside the SHA-256 of the schema, the guard of
`design@protocol@version-exchange`.

The command is a command of `xtask` (`design@ventus@mechanical-tasks-as-commands`) that runs the
generator through cargo, and `xtask` does not depend on the protocol crate. `xtask` builds the
checker and the gates (`design@ventus@maintenance-crate`), and the aliases `cargo klarch` and
`cargo x` build it before each run (`path@ventus@.cargo/config.toml`): with the protocol crate as a
dependency, a tree where that crate does not compile could run neither the checker nor the gates,
and every change to the protocol crate would rebuild `xtask` before the next `cargo klarch`.

It derives from `goal@easy-adaptation`, which asks that a backend can be written in any language:
an author who does not read Rust reads the schema and the document. A file generated from the types
cannot differ from what the crate encodes and decodes, which defeats one rival, the protocol stated
in prose alone, whose text would drift from the code with no test to report it. The other rival, a
hand-written schema from which the Rust types are generated, met no fact against it: types as the
source over a hand-written schema, which no goal ranks, is the session's ranking, and a fact that
ranks the two reopens it.

### A backend written from the reference files alone shows them sufficient; the fixture is removed when the protocol version moves, and the check is made again when a release is prepared `##reference-shown-sufficient`

The package `path@ventus@tools/independent-test-backend/` is a backend whose writer was given, of
ventus, only `path@protocol@reference/protocol.md` and `path@protocol@reference/protocol.schema.json`,
with the documentation of Rust's standard library and of serde_json, and was told to read nothing
else of ventus. Its shell could reach the repository, so the isolation was the instruction, checked
afterwards against the list of its tool calls. It depends on `serde_json` alone and on no package
of the workspace, and its sources stay as the writer wrote them, changed only by `cargo fmt`.
`path@protocol@tests/independent_backend.rs` serves it through the supervision, one process per
role, and decodes the reply to `initialize` and the answer to each message of each role into the
crate's types. It writes an `initialize` with another version to each binary directly, since the
supervision sends only the crate's version, and decodes the refusal's data. It checks that the
stop ends each process at the end of its input. Its test `package_depends_on_serde_json_alone`
holds the dependency rule.

The change that moves `crate::PROTOCOL_VERSION` removes, in the same change, the package, its
member in the workspace's `Cargo.toml` and its entry in `Cargo.lock`, and that test file, and
rewrites every citation of `path@ventus@tools/independent-test-backend/` and of
`path@protocol@tests/independent_backend.rs`. The check is made again by a new writer, under the
same conditions, when a release of ventus is prepared; for the first release, a lead of
`issue@ventus@first-release-ends-no-compatibility` carries it.

It derives from `goal@easy-adaptation`, which asks that a backend need no change to ventus and
that it can be written in any programming language. The argument links that goal to the generated
files: an author who does not write Rust has only what `design@protocol@protocol-source`
generates, and the test shows, for one protocol version, that the two files are enough to answer everything ventus
sends, with no fact taken from the Rust source. Four rivals lose:

- Editing the fixture by hand when the protocol changes. Its editor has read the source of ventus,
  so the fixture then carries knowledge the files may not state, and its tests show nothing about
  the files. This is the fact that defeats it.
- Writing the fixture again at each version move. Removal over a new writer at each move: the
  owner ranked the cost of a new writer and its review at each protocol change above finding,
  between releases, a gap the files leave, which no goal ranks. The owner reported that the check
  is truly useful only close to a release, especially once better testing tools exist in ventus.
- Removing the fixture now that the check has been made once. Keeping it until the version moves
  over removing it now: the session ranked the cost of losing, until then, a test that shows the
  supervision serving a backend that links nothing of ventus above the cost of keeping a package
  and a test file until then, which no goal ranks.
- Keeping the fixture as a second implementation for differential tests against the crate's
  serving loop. Its answers to the error rows are untested, and two of them differ from recorded
  heads (`issue@ventus@backend-testing-tool`), so a difference would not tell a defect of the crate
  from one of the fixture.

## Messages of the project role

### A project backend answers ventus's questions about the project and its studies, each request carrying what its answer depends on `##project-messages`

A project backend serves these messages, whose types are in `path@protocol@src/project.rs`, each
asked at the moment given beside it:

- `project/studies`, once per campaign: every study of the project
  (`design@protocol@study-selection`);
- `project/prepare`, per study: the task that prepares the study, or none;
- `project/tasks`, per study, after its preparation: the study's tasks, each with its identity, the
  identities of the tasks it depends on, and its description (`design@protocol@task-description`).
  It is the task graph's one dynamic operation: the graph gains a study's tasks while the campaign
  runs, once that study's preparation has ended;
- `project/artifacts`, per study, once its tasks have ended, a failed task included: the artifacts
  and the attachments the study declares (`design@protocol@not-produced-declared`,
  `design@protocol@study-attachments`);
- `project/provenance`, per study: the version of the project the study was produced with, and what
  the backend's options and environment resolved to, by a name the backend chooses;
- `project/reference`, where the backend supplies one (`design@protocol@reference-supply`).

`project/studies` takes no params. `project/prepare`, `project/tasks`, `project/artifacts` and
`project/provenance` carry the study's identity and the absolute path of the run's directory, which
every path of the answer is relative to; `project/reference` carries the study's identity and the
reference as the user named it. An artifact names its kind and, where the project names one, its
comparator with its options, both ventus's (`design@ventus@builtin-comparators-only`), whether the
study may lack it, and its warnings (`design@protocol@backend-diagnostics`). A resumed campaign
compares what `project/provenance` reports then with what was recorded, a program's path and its
SHA-256 for instance; what follows a difference is `issue@ventus@detach-stop-resume`'s. The
behaviour of each message is built by later items, which may change its shape
(`design@ventus@no-compatibility-before-release`).

The set follows the method list of the earlier tool's `Backend` protocol, the inventory of what a
project answers, with every step that takes time returned as a task
(`design@protocol@heavy-work-as-tasks`). Each request carries the study and the run it is about
because a backend keeps no state ventus relies on between requests
(`design@protocol@stateless-backends`). `project/provenance` serves `goal@resumable-campaigns`,
which asks that a resume never mix work done on two versions of the project: only the backend can
report the facts a study's result depends on that ventus cannot see. No rival set was proposed.

### Work that can take time is a task that a project backend describes and an executor runs, never work done inside the backend's process `##heavy-work-as-tasks`

A project backend answers only questions that are cheap to answer. A study's preparation, the
result of `project/prepare`, its runs, the result of `project/tasks`, and any other long work, an
archive for instance, are task descriptions (`design@protocol@task-description`).

It derives from two goals. `goal@campaign-ends-early` asks for the order and the placement of the
work: work done inside a backend's process runs on ventus's host, where no scheduler places it.
`goal@complete-stop` asks that a stop reach all of a campaign's work: a stop reaches a task through
its handle (`design@protocol@handle-read-by-any-process`), and work inside a backend has none. The
rival, the earlier tool's shape, where preparation and finalisation run inside the backend, fails
both goals (`rejected@protocol@work-inside-backend`).

### Supplying a reference is an optional capability of a project backend, which returns the reference's artifacts and the version of the project that produced them `##reference-supply`

`project/reference` takes a study's identity and a reference as the user named it, and answers the
version of the project that produced the reference and, for each artifact of the study the
reference holds, its name and the absolute path of its file, which ventus copies into the run. A
backend that answers it declares the capability `reference` (`design@protocol@backend-capabilities`).
How a reference is matched to a campaign is `issue@ventus@checks-and-references`'s.

`design@ventus@no-reader-for-earlier-tool-records` rests on a project bringing the outputs of the
earlier tool through its own backend, and this message is that route. `goal@traceable-verdicts`
asks that a verdict name the version of the project that produced each side, so the reference's
version comes with its artifacts. A project may have no reference to supply, a feature a backend
may lack by its nature, hence a capability. No rival was proposed.

### A project backend lists every study, and ventus selects among them `##study-selection`

`project/studies` takes no params of its own and answers every study of the project, skipped ones
included, each with its identity, its labels, and, for a skipped study, why it is skipped. The
request carries no selection: ventus selects the studies a campaign runs, by their identities and
their labels.

A selection made by ventus works the same way in every project. The rival, a selection the backend
interprets, would let each project invent its own syntax for it
(`rejected@protocol@backend-side-selection`).

### A study's identity names the same study from one campaign to the next `##stable-study-identity`

A backend never derives a study's identity from anything that changes between campaigns. No type
can carry the rule, so the reference document and the doc comment of `Study` state it.

It derives from two goals: `goal@campaign-history` asks ventus to show the history of each study's
declared results over time, and `goal@human-approval` asks that the approval states of each study be
kept over time; both are kept under the study's identity, so an identity that changed would start a
new history and lose the approvals. No rival was proposed.

### What a backend tells the user that is no failure travels in its answers, and its standard error stays its log `##backend-diagnostics`

A skipped study carries its reason in `project/studies`, and each artifact carries a list
`warnings` in `project/artifacts`, each in words the user reads. These are the two sites the
protocol has. A skipped study is shown in the record and the report with its reason; whether it
fails the verdict is `issue@ventus@checks-and-references`'s.

A backend's standard error is free text that the supervision copies into a log and parses no line
of (`design@protocol@logs-on-stderr`), so a warning written there reaches the user only through a
reading of the whole log, among the backend's debug lines. The rival, diagnostics on standard error
alone, loses that warning (`rejected@protocol@diagnostics-on-stderr-only`).

### A file a study declares and did not produce is declared with the status `not-produced` and its reason, never left out `##not-produced-declared`

Each artifact and each attachment of `project/artifacts` carries the member `status`: `produced`
with its path relative to the run's directory, or `not-produced` with the reason, in words the user
reads. `project/artifacts` is answered once the study's tasks have ended, a failed task included.
How an artifact not produced enters the verdict is `issue@ventus@checks-and-references`'s.

It derives from `goal@strict-verdicts`, which says that a checked result missing on either side is
shown, never passed over: an artifact the study did not produce reaches ventus as missing, with the
reason the backend knows. An attachment left out of the answer would leave nothing to say that it
was expected. The rival, a file not produced left out of the answer, leaves nothing to tell an
artifact that failed from one the study has none of (`rejected@protocol@not-produced-left-out`).

### `project/artifacts` declares attachments beside the artifacts: files the record keeps and the report links, which nothing checks `##study-attachments`

An attachment has a name, unique within the study, and a status, with its path or why it was not
produced (`design@protocol@not-produced-declared`). No comparator checks it.

It derives from `goal@durable-record`, which says that the record holds ventus's own logs and those
the project declares: an attachment is how a project declares a file the record keeps. Declared as
an artifact, a file whose bytes change on every run, an archive for instance, would fail the check
of identical bytes that `goal@strict-verdicts` applies where no looser comparison is declared. The
rival, an artifact with a role that is never compared, gives a role to a file that no comparison
counts (`rejected@protocol@attachment-as-uncompared-artifact`).

## Messages of the executor role

### An executor backend declares in its reply to `initialize` the capacity of each resource and its polling interval `##executor-declaration`

The reply of an executor backend holds the member `executor`, whose types are in
`path@protocol@src/executor.rs`: the capacity of each resource, by the name a task's resources use
(`design@protocol@task-description`), each an amount and a flag that says whether tasks may
together ask more of it than the amount; and the interval ventus waits between two reads of its
tasks' states, in seconds. An executor that is itself a scheduler accepts tasks beyond its capacity
and reports them `queued` (`design@protocol@task-states`). How ventus uses the flag is
`issue@ventus@scheduling-policy`'s; whether it holds tasks back from such an executor is
`issue@ventus@cluster-executor`'s.

The declaration is made at the handshake, as the capabilities are
(`design@protocol@backend-capabilities`), so that ventus knows the resources before any task is
placed. The interval is the executor's, since only the executor knows how often it may be asked:
PSI/J's batch executor polls every 30 seconds by default (`path@ventus@docs/grounding/psij.md`),
and a Parsl provider declares its own `status_polling_interval`
(`path@ventus@docs/grounding/parsl.md`). No rival was proposed.

### `executor/start` returns an opaque handle, from which any process of the executor backend reads the task's state, its exit status included `##handle-read-by-any-process`

A handle is any JSON value, which ventus stores and passes back unchanged. A process of the
executor backend started later, with no memory of the one that started the task, and that is not
the task's parent, reads the task's state from the handle alone, which `executor/status`,
`executor/kill` and `executor/wait` carry with no other member of the task: a local executor's
handle names, for instance, a file where a wrapper writes the task's exit status. What a
handle holds is `issue@ventus@graph-engine-and-local-executor`'s and
`issue@ventus@detach-stop-resume`'s.

A backend's process can end at any time, and ventus restarts it, runs several of them, and resumes
a campaign with new ones (`design@protocol@stateless-backends`); `goal@resumable-campaigns` asks
that a resume keep what had finished, so a task's exit status must survive the process that started
it. The rival, a handle that keeps only a process id, loses the exit status after a reattach: PSI/J's
local executor, which keeps only a process id, reports exit code 0 for every job it reattached, as
measured in `path@ventus@docs/grounding/psij.md`, section "A measurement of the design session",
with the command that takes it again (`rejected@protocol@pid-only-handle`).

### A task's state is one of the states the protocol names, each with a free sub-state, and a task whose end the executor cannot read is `undetermined`, never ended with exit code 0 `##task-states`

The states are `queued`, `running`, `ended` with exactly one of an exit code and a signal,
`timed-out`, ended by the executor at the end of its walltime, and `undetermined`, a task the
executor lost track of; each may carry a free sub-state, `detail`, in the executor's words, such as
a scheduler's own state. ventus never counts an `undetermined` task as passed.

It derives from `goal@strict-verdicts`, which forbids a verdict more lenient than the project
declared: a task whose exit status is lost has no outcome ventus can check, and counting it as
passed would be such a verdict. PSI/J reporting exit code 0 for such a job
(`design@protocol@handle-read-by-any-process`) is the failure the state `undetermined` excludes. DRMAA2 names the same state, `UNDETERMINED`, and a sub-state,
`jobSubState` (`path@ventus@docs/grounding/drmaa2.md`); Parsl keeps `TIMEOUT` apart from `FAILED`
on purpose (`path@ventus@docs/grounding/parsl.md`), so that a task the executor ended is told from
one that failed. No rival set of states was proposed.

### Every executor message about tasks already started takes a list of handles, never one handle `##batched-handle-calls`

The messages built are `executor/status`, `executor/kill` and `executor/wait`. `executor/status`
and `executor/wait` answer one state per handle, in the order of the request's handles.

PSI/J, Parsl, Snakemake and Nextflow all batch their status and cancel calls, to spare the
scheduler, and PSI/J's specification says that querying each job "can overwhelm the LRM"
(`path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/parsl.md`,
`path@ventus@docs/grounding/snakemake-executor-plugins.md`,
`path@ventus@docs/grounding/nextflow.md`). The rival, one handle per call, sends a cluster's
scheduler one query per task (`rejected@protocol@one-handle-per-call`).

### `executor/kill` asks tasks to end and answers before they have ended `##kill-is-a-request`

`executor/kill` answers an empty object, and ventus reads the tasks' states until each is final.

The nearest rival, a kill that answers once its tasks have ended, would hold the backend process's
one request in flight (`design@protocol@one-request-at-a-time`) for as long as ending them takes,
a scheduler's own delay included, during which that process answers nothing else. PSI/J treats a
kill as a request, not a result, too (`path@ventus@docs/grounding/psij.md`).

### `executor/wait` answers as soon as one of the tasks it names changes state, or when its timeout passes `##executor-wait`

`executor/wait` takes handles and a timeout in seconds, and answers the tasks' states. The simplest
executor sleeps until the timeout, then answers the states as they are.

It derives from `goal@campaign-ends-early`, which asks for the order and the placement of the work:
a core left idle between a task's end and the next read of its state is a loss of placement. With
`executor/wait`, that delay is each executor's own, not one ventus imposes. One process of the
backend waits while ventus sends `executor/start` and `executor/kill` to another
(`design@protocol@one-request-at-a-time`, `design@protocol@stateless-backends`). The rival, reading
states by `executor/status` alone every polling interval, delays a dependent task by up to one
interval after its dependency ends. It would hold only if that delay were the speed of a step,
which the goal leaves out; it is not: no step runs during it, the dependency having ended and its
dependent not having started, and a core that stays idle meanwhile is work placed later than the
resources allow, which the goal names (`rejected@protocol@status-polling-alone`).

## Tasks

### A task carries what an executor needs to run it, every path relative to the run's directory, which every host that runs a task sees at the same place `##task-description`

A task description, in `path@protocol@src/task.rs`, is the result of `project/prepare` and an
element of the result of `project/tasks`, and the params of `executor/start`. It holds:

- the command, its program first;
- the environment variables it adds to the executor's environment, unsetting none;
- the directory it runs in, and the files its standard output and its standard error are written
  to, each relative to the run's directory;
- its walltime, in seconds, counted from its start, not from its wait in a queue; optional, its
  absence meaning that the task asks for none. What an executor applies then, and any timeout of
  ventus on a task, are `issue@ventus@detach-stop-resume`'s;
- its resources, an open dictionary of non-negative integers: `cores`, required, counted per
  process; `processes`, 1 where absent (`design@protocol@parallel-launch`); and any other name, a
  resource an executor declares among its capacities under the same name
  (`design@protocol@executor-declaration`). A name the executor does not declare is reported when
  the campaign is created, under the outcome `issue@ventus@scheduling-policy` decides; a misspelled
  `processes` is such a name (`design@protocol@result-members-refused`).

The run's directory is seen at the same place from every host; staging files to a host that does
not see it is `issue@ventus@cluster-executor`'s.

The prior-art survey read the need for each field (`path@ventus@docs/grounding/psij.md`,
`path@ventus@docs/grounding/drmaa2.md`, `path@ventus@docs/grounding/flux-jobspec.md`): the output
files, so that a task's output lands in the record, which `goal@durable-record` asks to be
self-contained; a walltime, since "specifying a walltime is often necessary to prevent LRMs from
prematurely terminating a job", as PSI/J notes; a stated rule on the filesystem; and room for
resource names added later, since PSI/J added `memory` to its resource specification after its
first version. PSI/J and DRMAA2 add to the inherited environment by default. The rival, a task that
also unsets variables, adds a member every executor must apply, where a project that needs a clean
environment wraps its command, in `env -i` for instance (`rejected@protocol@env-unset`).

### A task declares its processes and the cores of each, and its own command launches its processes `##parallel-launch`

The resources of a task say how many processes it starts, `processes`, and how many cores each
uses, `cores`. The executor starts the task's command once, and the command starts its processes
itself, `mpirun` for instance.

A count of cores alone does not say whether a task is one process of 8 threads or 8 processes, and
an executor for a cluster's scheduler needs to know, an inference of the prior-art survey
(`path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/flux-jobspec.md`). A project's
command already launches its own processes: TrioCFD's `trust` launches `mpirun` itself, and inside a
Slurm allocation `mpirun` takes the allocation it is given, an assumption of the session, not
checked against TRUST's sources. The rival, an executor that owns the launcher, `mpirun` on a
workstation and `srun` on Slurm, is more portable, and fights a project that has its own launcher
(`rejected@protocol@executor-owns-launcher`).

### An executor backend gives a task neither its standard input nor its standard output `##task-stdio-not-inherited`

An executor backend starts each task with a standard input and a standard output other than its
own: the task's standard output and standard error go to the files its description names
(`design@protocol@task-description`), and its standard input is none of the backend's. How the local
executor does so is `issue@ventus@graph-engine-and-local-executor`'s. No type carries the rule, so
the reference document states it.

A backend's standard input carries ventus's requests and its standard output the backend's answers,
protocol messages only, one per line (`design@protocol@transport-framing`,
`design@protocol@stdout-protocol-only`). A task that inherited the backend's standard output would
write lines that are no message into the stream, and one that inherited its standard input would
read bytes of the requests ventus writes to the backend. The rival is what starting a process does
by default: the process inherits the standard input and output of its parent.

### A duration is a JSON number of seconds, in a member whose name ends in `_s` `##durations-in-seconds`

The durations of the protocol are a task's `walltime_s`, an executor's `polling_interval_s` and the
`timeout_s` of `executor/wait`.

It is the earlier tool's convention, as its `TERMINATE_GRACE_S` in
`path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`, on TrioCFD's branch `next`,
shows. The nearest rival, a duration in a member whose name carries no unit, leaves the unit to the
reference document, where a unit in the name tells an author the unit at each site.

## Options of a backend

### A backend declares its options in its reply to `initialize`, each with a type and a default, and ventus knows none by name `##backend-options`

A project or executor backend declares its options in its reply to `initialize`, each with a name,
a type, among a string, an integer, a number, a boolean and a choice among listed strings, a
default and a one-line description; the types are in `path@protocol@src/options.rs`. Checking each
value against its declaration, setting values, listing the options and recording them are
`issue@ventus@graph-engine-and-local-executor`'s.

It derives from `goal@reuse-across-projects`, which says that ventus assumes no vocabulary of the
project: ventus knows no option by name, and reads, checks and records each from its declaration.
The earlier tool's choice of a program to run worked for one option its core knew by name, and this
is its generic form. The rival, free arguments passed to the backend unparsed, leaves ventus able
neither to check, list nor record them by name (`rejected@protocol@unparsed-backend-arguments`).

### ventus sends the values of a backend's options in `initialize`, the same in every `initialize` of the backend `##option-values-in-initialize`

The params of `initialize` carry option values by name, an empty object where none is sent. The
supervision sends the same values in every `initialize`, to every process of the backend, its
restarts included. A backend refuses a value it cannot accept with the error -32003, whose data
names the option and the reason, row 10 of `design@protocol@error-codes`, and it stays
uninitialised; the supervision reports the refusal to its caller as
`SupervisionErrorKind::InitializeRefused`. Which values the first `initialize` of a campaign
carries, while ventus reads the declarations only in its reply, is
`issue@ventus@graph-engine-and-local-executor`'s.

The values travel in `initialize`, which every process and every restart receives, at no cost beyond
that request, so a backend holds them without keeping state between requests
(`design@protocol@stateless-backends`). The rival, values sent with every request, repeats them and
lets two requests of one campaign carry different values
(`rejected@protocol@options-per-request`).

### An option applies to the whole campaign, never to one study `##options-per-campaign`

A backend reads an option's value as a setting of the whole campaign.

The values are the same in every `initialize` of a campaign
(`design@protocol@option-values-in-initialize`). The rival, an option given to one study, would run
the studies of one campaign on different builds of the project, a program chosen by an option for
instance, so that the verdicts of one campaign would rest on two builds.

### An option never removes an artifact from what a backend declares for a study `##option-removes-no-artifact`

No value of a backend's options removes an artifact from those the backend declares for a study.

It applies `design@ventus@checks-selected-per-study`. The rival, an option that removes an
artifact, would be a setting outside the project's declaration for the study that changes which
results are checked, which that head rules out.

### An option holds no secret `##options-hold-no-secret`

A backend declares no option whose value is a secret, and the reference document says so to its
author. A secret a backend uses travels in its environment (`design@protocol@backend-environment`).

ventus records the values of the options with the run, as it records each option from its
declaration (`design@protocol@backend-options`), a recording that
`issue@ventus@graph-engine-and-local-executor` builds, so a secret given as an option would be
written into the record. No rival was proposed.

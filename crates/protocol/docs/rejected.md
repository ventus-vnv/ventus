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

### Params of `initialize` given by position `##initialize-params-by-position`

`live`. The meaning of an array would change with every field a later version of the protocol adds
to `initialize`, where a name keeps each field's meaning. It would change the params of the
`initialize` request.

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

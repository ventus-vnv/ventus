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

`live`. POSIX gives a process's exit status to its parent, through `waitpid`, and to no other
process. An executor backend started for one call ends before the tasks it started, so it could not
learn that one had ended with its exit status: it would need a wrapper around every task writing
the status to a file, and every end of a task would become a poll. The Linux mechanisms that let
another process learn of an exit, a subreaper set with `PR_SET_CHILD_SUBREAPER` and a descriptor
from `pidfd_open`, are not portable, and Windows is not out of scope, on the owner's word (recorded
in `issue@ventus@goal-reuse-across-projects`); a `pidfd_open` descriptor also gives no exit status
to a process that is not the parent. It would change how ventus starts and talks to a backend.

### JSON-RPC 2.0 batches, answered by an array of responses `##jsonrpc-batches`

`live`. MCP removed JSON-RPC batching from its protocol (`path@ventus@docs/grounding/mcp.md`), ventus
sends no batch, and with one request in flight a batch carries no work that a message's params
cannot carry. Accepting batches would ask every backend author to answer an array.

### Capability flags in place of a protocol version, as DAP and LSP chose `##version-flags`

`live`. DAP and LSP chose flags so that older clients keep working
(`path@ventus@docs/grounding/dap.md`, `path@ventus@docs/grounding/lsp.md`), which is the goal
`design@ventus@no-compatibility-before-release` rejects before the first release. It would change
the `initialize` exchange.

### One program per role `##one-program-per-role`

`live`. It is simpler to check, and a project's own comparators would need a second program beside
its project backend. It would change the roles a reply to `initialize` declares.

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

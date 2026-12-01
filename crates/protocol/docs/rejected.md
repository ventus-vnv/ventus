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

`live`. Only a process's parent receives its exit status (POSIX `waitpid`), so an executor backend
started for one call could not learn that a task it started had ended: it would need a wrapper
around every task writing the status to a file, and every end of a task would become a poll. It
would change how ventus starts and talks to a backend.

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

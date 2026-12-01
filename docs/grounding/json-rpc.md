# JSON-RPC 2.0

## Sources

Read on 2026-12-01:

- the JSON-RPC 2.0 specification, https://www.jsonrpc.org/specification

## What was not read

Nothing the survey names.

## What the survey established

### Framing and message format

JSON-RPC 2.0 is transport agnostic. A notification has no `id` and gets no reply. Reserved error
codes: -32700 parse error, -32600 invalid request, -32601 method not found, -32602 invalid params,
-32603 internal error, -32000 to -32099 implementation-defined. It allows batches (arrays of
requests).

MCP uses JSON-RPC over stdio with newline framing, and MCP 2025-06-18 removed JSON-RPC batching,
as `path@ventus@docs/grounding/mcp.md` records.

## The survey's implications for ventus

- The survey's implication: it confirms one JSON message per line: MCP does exactly this over
  stdio, with JSON-RPC 2.0. Compact JSON escapes newlines inside strings, so the rule "no embedded
  newline" holds for any standard serializer used without pretty-printing (inference).
- The survey's implication: no JSON-RPC batches. MCP removed them; ventus can state that it never
  sends or accepts one. Batching of work belongs in a message's params, as section 7 argues [the
  survey's section on job states, notification versus polling and reattach, where query and kill
  take a list of handles].
- On transport and framing, the survey proposes: never use JSON-RPC batches (MCP removed them).

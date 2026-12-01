# HashiCorp go-plugin

## Sources

Read on 2026-12-01, from the main branch of https://github.com/hashicorp/go-plugin, with `gh api`:

- the README of the repository;
- `path@elsewhere@docs/internals.md`;
- `path@elsewhere@docs/guide-plugin-write-non-go.md`;
- `path@elsewhere@client.go`;
- `path@elsewhere@server.go`.

## What was not read

The go-plugin behaviour when the host dies. The survey states that nothing it concludes rests on
it.

## What the survey established

### Framing and message format

go-plugin uses stdout only for one handshake line, `CORE|APP|NETWORK-TYPE|ADDR|PROTOCOL`, then
talks gRPC or net/rpc over a Unix socket or TCP. It redirects the plugin's `os.Stdout` and
`os.Stderr` to pipes after the handshake (`path@elsewhere@server.go`), so library output cannot
corrupt the channel.

### Versions and capabilities

The core protocol version must equal 1, "Any other value will cause your plugin to not load". The
host passes its acceptable app versions in the `PLUGIN_PROTOCOL_VERSIONS` environment variable; the
plugin picks the highest it shares; the host then checks an exact match and fails with
"incompatible API version with plugin. Plugin version: X, Client versions: [...]"
(`path@elsewhere@client.go`, `checkProtoVersion`). A magic-cookie environment variable checks that
the binary was meant to be run as a plugin; it is "not a security measure, just a UX feature".
Start times out after 1 minute by default (`StartTimeout`).

### Lifecycle

`Kill` closes the RPC client, waits 2 seconds for a graceful exit, then kills the process
(`path@elsewhere@client.go`). "A panic in a plugin doesn't panic the plugin user." The host reads
the plugin's stderr line by line and parses JSON log lines (hclog format) into levelled log
entries, other lines by `[DEBUG]`-style prefixes. `ReattachConfig` (`Pid`, `Addr`, `Protocol`,
`ProtocolVersion`) lets a new host reconnect to a running plugin.

### What came after the first version

The `PROTOCOL` field of the handshake is optional "(older versions)" and defaults to net/rpc; the
version list in `PLUGIN_PROTOCOL_VERSIONS` and `VersionedPlugins` were added later; the code still
serves "a legacy client that did not send a PLUGIN_PROTOCOL_VERSIONS list".

Item 7 of the survey's list of recurring additions across its sources: a way to name the version
offered, then the version agreed (go-plugin, Jupyter, MCP).

## A measurement of the design session

A measurement the design session took on the copy of `path@elsewhere@client.go` that the survey
downloaded, read on 2026-12-01 on the main branch: the version check skips, at line 1045
(`if serverVersion != version`), every version that differs from the plugin's, and returns the
error "incompatible API version with plugin" at line 1051. The command that shows it again, whose
line numbers follow the branch as it is when run:

```
curl -s https://raw.githubusercontent.com/hashicorp/go-plugin/main/client.go | grep -n 'serverVersion != version\|incompatible API version'
```

## The survey's implications for ventus

- The survey's implication: the risk go-plugin guards against. A library that prints to stdout
  inside a backend corrupts the stream. A task process that inherits the executor backend's stdout
  does the same (inference). The executor backend must never let a task inherit its stdin or
  stdout.
- The survey's implication: it confirms an exact version and a refusal: go-plugin and CTest refuse
  any version they do not know. MCP's error shape (`supported`, `requested`) gives the user both
  versions; ventus can carry the same two values in the refusal's `data`.
- The survey's implication: a start timeout (go-plugin: 1 minute) and a rule that nothing but
  `initialize` is accepted first (LSP -32002).
- The survey's implication: who chooses the version. In go-plugin the host offers a list and the
  plugin chooses; in MCP the client offers one and the server may counter. With one exact version
  and no compatibility, the core sends its version and the backend accepts it or refuses with both
  values; no counter offer is needed.
- The survey's implication: structured logs on stderr: go-plugin shows the value of a
  JSON-per-line log format with a level, read by the host. `goal@durable-record` requires ventus's
  own logs in the record, so the core should capture each backend's stderr into the record
  (inference). The format can be "free text, or one JSON object per line with `level` and
  `message`".
- The survey's finding of what does not transfer: go-plugin reattach to a running plugin process.
  ventus's backends hold no state, so after a core restart they are started again; only tasks are
  reattached (section 7 [the survey's section on job states, notification versus polling and
  reattach]).
- The survey's implication on its list of recurring additions: item 7 is settled by the exact
  version.
- On transport and framing, the survey proposes: require an executor backend to give no task its
  stdin or stdout.
- On the version exchange, the survey proposes: the core sends its exact version in `initialize`;
  the backend accepts or refuses with `data: {supported, requested}` (MCP's shape, go-plugin's
  exact match).
- On the lifecycle of a backend, the survey proposes: stop by closing stdin, waiting, SIGTERM, then
  SIGKILL (MCP; go-plugin waits 2 seconds). A start timeout (go-plugin: 1 minute). Capture stderr
  into the campaign record, free text or one JSON object per line with a level (go-plugin's hclog
  parsing).

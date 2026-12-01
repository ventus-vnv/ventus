# Jupyter messaging

## Sources

Read on 2026-12-01:

- the messaging specification of `jupyter_client`,
  https://jupyter-client.readthedocs.io/en/latest/messaging.html

## What was not read

Nothing the survey names.

## What the survey established

### Framing and message format

Jupyter uses ZeroMQ sockets, several channels, and a connection file. Not comparable on framing.

### Versions and capabilities

Jupyter puts `version` in every message header (since 5.0) and `protocol_version` X.Y.Z in
`kernel_info_reply`; it defines no mismatch procedure; both sides "should allow unexpected message
types, and extra fields in known message types".

### Lifecycle

`shutdown_request` with a `restart` flag; a heartbeat socket detects a dead kernel; a `starting`
status is published once at start.

### Cancellation and progress

`interrupt_request` on a separate control channel (added 5.3) for kernels that cannot take a
signal.

### What came after the first version

5.0 added the `version` header field; 5.3 added message-based interrupts for kernels that cannot
take signals; 5.4 moved shutdown to the control channel; 5.5 added `supported_features` in place of
a single flag; 5.6 added a startup handshake.

Items of the survey's list of recurring additions across its sources that name Jupyter:

- item 1: progress and cancellation of long requests (LSP 3.15 and 3.17, Jupyter 5.3);
- item 2: a way to stop work that cannot take a signal (Jupyter 5.3);
- item 7: a way to name the version offered, then the version agreed (go-plugin, Jupyter, MCP).

## The survey's implications for ventus

- The survey's implication on its list of recurring additions: the first version should carry
  items 1, 3, 5 and 6 at least as a stated rule, since each changed an interface others consume
  when it came late. Item 7 is settled by the exact version. Item 2 is covered if killing the
  backend process is always allowed (section 5 [the survey's section on cancellation and
  progress]).
